use crate::catalog::{self,Kind,Tweak,TWEAKS};
use std::{io::{self,Write},fs::{self,OpenOptions},path::{Path,PathBuf},os::windows::process::CommandExt,process::Command,ptr::null_mut,time::{SystemTime,UNIX_EPOCH}};
use winreg::{RegKey,enums::*};
use windows_sys::{core::GUID,Win32::{Foundation::*,System::{Power::*,SystemInformation::*,Threading::*},Storage::FileSystem::*,Globalization::*,UI::Shell::IsUserAnAdmin}};
type R<T>=Result<T,String>;
const POWER_ROOT:&str=r"SYSTEM\CurrentControlSet\Control\Power";
const FAST_ROOT:&str=r"SYSTEM\CurrentControlSet\Control\Session Manager\Power";
fn err(e:impl std::fmt::Display)->String{e.to_string()}
fn root(m:bool)->RegKey{RegKey::predef(if m{HKEY_LOCAL_MACHINE}else{HKEY_CURRENT_USER})}
pub fn admin()->bool{unsafe{IsUserAnAdmin()!=0}}
fn read_reg(m:bool,path:&str,name:&str)->R<Option<u32>>{
 let k=match root(m).open_subkey_with_flags(path,KEY_READ|KEY_WOW64_64KEY){Ok(k)=>k,Err(e) if e.kind()==io::ErrorKind::NotFound=>return Ok(None),Err(e)=>return Err(err(e))};
 match k.get_raw_value(name){Ok(v) if v.vtype==REG_DWORD&&v.bytes.len()==4=>Ok(Some(u32::from_le_bytes(v.bytes.try_into().unwrap()))),Ok(_)=>Err("Нестандартный тип параметра: без изменения".into()),Err(e) if e.kind()==io::ErrorKind::NotFound=>Ok(None),Err(e)=>Err(err(e))}
}
fn write_reg(m:bool,path:&str,name:&str,value:Option<u32>)->R<()>{
 if let Some(v)=value{let (k,_)=root(m).create_subkey_with_flags(path,KEY_SET_VALUE|KEY_QUERY_VALUE|KEY_WOW64_64KEY).map_err(err)?;k.set_value(name,&v).map_err(err)?;}
 else{match root(m).open_subkey_with_flags(path,KEY_SET_VALUE|KEY_WOW64_64KEY){Ok(k)=>match k.delete_value(name){Ok(())=>{},Err(e) if e.kind()==io::ErrorKind::NotFound=>{},Err(e)=>return Err(err(e))},Err(e) if e.kind()==io::ErrorKind::NotFound=>{},Err(e)=>return Err(err(e))}}
 if read_reg(m,path,name)?!=value{return Err("Проверка записанного значения не прошла".into())}Ok(())
}
fn token(v:Option<u32>)->String{v.map(|n|n.to_string()).unwrap_or_else(||"-".into())}
fn untoken(s:&str)->R<Option<u32>>{if s=="-"{Ok(None)}else{Ok(Some(s.parse::<u32>().map_err(err)?))}}
pub fn guid(s:&str)->R<GUID>{
 let p:Vec<&str>=s.split('-').collect(); if p.len()!=5||p.iter().map(|p|p.len()).collect::<Vec<_>>()!=[8,4,4,4,12]{return Err("GUID: неверный формат".into())}
 let a=u32::from_str_radix(p[0],16).map_err(err)?;let b=u16::from_str_radix(p[1],16).map_err(err)?;let c=u16::from_str_radix(p[2],16).map_err(err)?;
 if !s.is_ascii(){return Err("GUID: неверные символы".into())}
 let tail=format!("{}{}",p[3],p[4]);let mut d=[0u8;8];for i in 0..8{d[i]=u8::from_str_radix(&tail[i*2..i*2+2],16).map_err(err)?;}Ok(GUID{data1:a,data2:b,data3:c,data4:d})
}
fn guidstr(g:&GUID)->String{format!("{:08x}-{:04x}-{:04x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",g.data1,g.data2,g.data3,g.data4[0],g.data4[1],g.data4[2],g.data4[3],g.data4[4],g.data4[5],g.data4[6],g.data4[7])}
fn werr(n:u32)->R<()>{if n==0{Ok(())}else{Err(err(io::Error::from_raw_os_error(n as i32)))}}
fn active()->R<GUID>{unsafe{let mut p=null_mut();werr(PowerGetActiveScheme(null_mut(),&mut p))?;if p.is_null(){return Err("Нет активной схемы".into())}let g=*p;LocalFree(p.cast());Ok(g)}}
fn read_power(plan:&GUID,sub:&str,setting:&str,dc:bool)->R<u32>{let s=guid(sub)?;let k=guid(setting)?;let mut v=0;unsafe{werr(if dc{PowerReadDCValueIndex(null_mut(),plan,&s,&k,&mut v)}else{PowerReadACValueIndex(null_mut(),plan,&s,&k,&mut v)})?;}Ok(v)}
fn write_power(plan:&GUID,sub:&str,setting:&str,v:u32,dc:bool)->R<()>{
 let s=guid(sub)?;let k=guid(setting)?;
 unsafe{werr(if dc{PowerWriteDCValueIndex(null_mut(),plan,&s,&k,v)}else{PowerWriteACValueIndex(null_mut(),plan,&s,&k,v)})?;if guidstr(&active()?)==guidstr(plan){werr(PowerSetActiveScheme(null_mut(),plan))?;}}
 if read_power(plan,sub,setting,dc)?!=v{return Err("Настройка питания не подтвердилась".into())}Ok(())
}
fn choose_plan(s:&str)->R<()> {let p=guid(s)?;unsafe{werr(PowerSetActiveScheme(null_mut(),&p))?;}if guidstr(&active()?)!=guidstr(&p){return Err("Схема питания не активировалась".into())}Ok(())}
fn decode_oem(b:&[u8])->String{unsafe{if b.is_empty(){return String::new()}let n=MultiByteToWideChar(CP_OEMCP,0,b.as_ptr(),b.len() as i32,null_mut(),0);if n<=0{return String::from_utf8_lossy(b).into_owned()}let mut a=vec![0u16;n as usize];MultiByteToWideChar(CP_OEMCP,0,b.as_ptr(),b.len() as i32,a.as_mut_ptr(),n);String::from_utf16_lossy(&a)}}
fn system_tool(rel:&str)->PathBuf{PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_else(||"C:\\Windows".into())).join("System32").join(rel)}
pub fn command(rel:&str,args:&[&str],utf8:bool)->R<String>{
 let o=Command::new(system_tool(rel)).args(args).creation_flags(0x08000000).output().map_err(err)?;
 let decode=|s:&[u8]|if utf8{String::from_utf8_lossy(s).into_owned()}else{decode_oem(s)};
 let out=format!("{}{}",decode(&o.stdout),decode(&o.stderr));
 if !o.status.success(){Err(format!("{}: код {:?}\n{}",rel,o.status.code(),out.trim()))}else{Ok(out)}
}
pub fn ps(script:&str)->R<String>{let s=format!("[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false); $ErrorActionPreference='Stop'; {script}");command(r"WindowsPowerShell\v1.0\powershell.exe",&["-NoLogo","-NoProfile","-NonInteractive","-Command",&s],true)}
fn hiber_snapshot()->R<String>{unsafe{let mut c:SYSTEM_POWER_CAPABILITIES=std::mem::zeroed();if GetPwrCapabilities(&mut c)==0{return Err("Не удалось получить состояние гибернации".into())}
 let present=c.HiberFilePresent!=0;let full=if !present{false}else{IsPwrHibernateAllowed()!=0||c.SystemS4!=0};
 let size=read_reg(true,POWER_ROOT,"HiberFileSizePercent")?;
 let fast=read_reg(true,FAST_ROOT,"HiberbootEnabled")?;
 Ok(format!("{},{},{},{}",present as u32,full as u32,token(size),token(fast)))}}
fn parse_hiber(s:&str)->R<(bool,bool,Option<u32>,Option<u32>)>{let p:Vec<_>=s.split(',').collect();if p.len()!=4||!["0","1"].contains(&p[0])||!["0","1"].contains(&p[1]){return Err("Неверная запись гибернации".into())}let size=untoken(p[2])?;if size.is_some_and(|x|x>100){return Err("Размер гибернации вне диапазона".into())}Ok((p[0]=="1",p[1]=="1",size,untoken(p[3])?))}
fn set_hiber(on:bool)->R<()>{if on{command("powercfg.exe",&["/hibernate","on"],false)?;command("powercfg.exe",&["/hibernate","/type","full"],false)?;}else{command("powercfg.exe",&["/hibernate","off"],false)?;}
 let s=hiber_snapshot()?;let (present,full,..)=parse_hiber(&s)?;if present!=on||(on&&!full){return Err("Режим гибернации не подтвердился".into())}Ok(())}
fn restore_hiber(s:&str)->R<()>{let (present,full,size,fast)=parse_hiber(s)?;
 if !present{command("powercfg.exe",&["/hibernate","off"],false)?;}
 else{command("powercfg.exe",&["/hibernate","on"],false)?;if full{command("powercfg.exe",&["/hibernate","/type","full"],false)?;if let Some(sz)=size{if sz>=50{command("powercfg.exe",&["/hibernate","/size",&sz.to_string()],false)?;}else if sz==0{command("powercfg.exe",&["/hibernate","/size","0"],false)?;command("powercfg.exe",&["/hibernate","/type","full"],false)?;}}}else{command("powercfg.exe",&["/hibernate","/size","0"],false)?;command("powercfg.exe",&["/hibernate","/type","reduced"],false)?;}}
 write_reg(true,FAST_ROOT,"HiberbootEnabled",fast)?;
 let (a,b,restored_size,restored_fast)=parse_hiber(&hiber_snapshot()?)?;if present!=a||(a&&full!=b)||restored_fast!=fast||(a&&size.is_some_and(|x|x>=50)&&restored_size!=size){return Err("Режим гибернации не восстановлен".into())}Ok(())
}
const ULTIMATE:&str="e9a42b02-d5df-448d-aa00-03f14749eb61";
const HOPE_ULTIMATE:&str="8dd2d167-9beb-49d4-b3bc-b0c605e8f20a";
fn set_plan(s:&str)->R<()>{if s!=ULTIMATE{return choose_plan(s)}
 let plans=command("powercfg.exe",&["/list"],false)?.to_ascii_lowercase();
 if plans.contains(ULTIMATE){return choose_plan(ULTIMATE)}
 if !plans.contains(HOPE_ULTIMATE){command("powercfg.exe",&["/duplicatescheme",ULTIMATE,HOPE_ULTIMATE],false)?;}
 choose_plan(HOPE_ULTIMATE)
}
fn nic_path(g:&str)->R<String>{let k=guidstr(&guid(g)?);Ok(format!(r"SYSTEM\CurrentControlSet\Services\Tcpip\Parameters\Interfaces\{{{k}}}"))}
fn physical_guids()->R<Vec<String>>{ static CACHE:std::sync::OnceLock<std::sync::Mutex<Option<(std::time::Instant,Vec<String>)>>>=std::sync::OnceLock::new(); let cache=CACHE.get_or_init(||std::sync::Mutex::new(None)); if let Ok(guard)=cache.lock(){if let Some((at,data))=&*guard{if at.elapsed().as_secs()<2{return Ok(data.clone())}}}
 let output=ps(r#"$a=Get-NetAdapter -Physical | Where-Object Status -eq 'Up'; foreach($n in $a){if(Get-NetIPAddress -InterfaceIndex $n.ifIndex -AddressFamily IPv4 -ErrorAction SilentlyContinue){$n.InterfaceGuid.ToString().Trim('{}')}}"#)?;
 let mut g=Vec::new();for l in output.lines(){g.push(guidstr(&guid(l.trim())?));}g.sort();g.dedup();if g.is_empty(){return Err("Нет активных физических IPv4-адаптеров".into())}if let Ok(mut guard)=cache.lock(){*guard=Some((std::time::Instant::now(),g.clone()));}Ok(g)
}
fn nic_read(name:&str)->R<String>{let mut v=Vec::new();for g in physical_guids()?{let p=nic_path(&g)?;
 if root(true).open_subkey_with_flags(&p,KEY_READ|KEY_WOW64_64KEY).is_err(){continue}
 v.push(format!("{}:{}",g,token(read_reg(true,&p,name)?)));}
 v.sort();v.dedup();if v.is_empty(){return Err("Нет подходящих активных физических IPv4-адаптеров".into())}Ok(v.join(","))
}
fn nic_parse(s:&str)->R<Vec<(String,Option<u32>)>>{let mut v=Vec::new();for l in s.split(','){let(g,n)=l.split_once(':').ok_or("Неверная запись адаптера")?;let g=guidstr(&guid(g)?);if v.iter().any(|(x,_):&(String,Option<u32>)|x==&g){return Err("Адаптер продублирован".into())}v.push((g,untoken(n)?));}if v.is_empty()||v.len()>64{return Err("Неверное количество адаптеров".into())}Ok(v)}
fn nic_current(name:&str,old:&str)->R<String>{let mut v=Vec::new();for(g,_)in nic_parse(old)? {let p=nic_path(&g)?;root(true).open_subkey_with_flags(&p,KEY_READ|KEY_WOW64_64KEY).map_err(err)?;v.push(format!("{g}:{}",token(read_reg(true,&p,name)?)));}Ok(v.join(","))}
fn nic_apply(name:&str,value:u32,old:&str)->R<()>{for(g,_)in nic_parse(old)?{let p=nic_path(&g)?;root(true).open_subkey_with_flags(&p,KEY_READ|KEY_WOW64_64KEY).map_err(err)?;write_reg(true,&p,name,Some(value))?;}Ok(())}
fn nic_restore(name:&str,value:u32,old:&str)->R<()>{let mut problems=Vec::new();for(g,v)in nic_parse(old)?{let p=nic_path(&g)?;match root(true).open_subkey_with_flags(&p,KEY_READ|KEY_WOW64_64KEY){Ok(_)=>{},Err(e)=>{problems.push(format!("{g}: {e}"));continue}}match read_reg(true,&p,name){Ok(c) if c==v=>{},Ok(Some(c)) if c==value=>{if let Err(e)=write_reg(true,&p,name,v){problems.push(format!("{g}: {e}"))}},Ok(_)=>problems.push(format!("{g}: изменён извне")),Err(e)=>problems.push(format!("{g}: {e}"))}}
 if problems.is_empty(){Ok(())}else{Err(problems.join("; "))}
}
const NETCLASS:&str=r"SYSTEM\CurrentControlSet\Control\Class\{4d36e972-e325-11ce-bfc1-08002be10318}";
fn nic_class_path(g:&str)->R<String>{let valid=guidstr(&guid(g)?);let k=root(true).open_subkey_with_flags(NETCLASS,KEY_READ|KEY_WOW64_64KEY).map_err(err)?;
 for n in k.enum_keys().flatten(){if !n.bytes().all(|c|c.is_ascii_digit()){continue}let sub=match k.open_subkey(&n){Ok(k)=>k,Err(_)=>continue};let c=sub.get_value::<u32,_>("Characteristics").unwrap_or(0);
 if c&4==0{continue}
 if let Ok(id)=sub.get_value::<String,_>("NetCfgInstanceId"){if id.trim_matches(['{','}']).eq_ignore_ascii_case(&valid){return Ok(format!(r"{NETCLASS}\{n}"));}}}
 Err(format!("Не найден физический класс адаптера {valid}"))
}
fn pnp_snapshot()->R<String>{let mut v=Vec::new();for g in physical_guids()?{let p=nic_class_path(&g)?;v.push(format!("{g}:{}",token(read_reg(true,&p,"PnPCapabilities")?)))}Ok(v.join(","))}
fn pnp_current(old:&str)->R<String>{let mut o=vec![];for(g,_)in nic_parse(old)?{let p=nic_class_path(&g)?;o.push(format!("{g}:{}",token(read_reg(true,&p,"PnPCapabilities")?)))}Ok(o.join(","))}
fn pnp_target(v:Option<u32>,disable:bool)->u32{if disable{v.unwrap_or(0)|0x18}else{v.unwrap_or(0)&!0x18}}
fn pnp_apply(old:&str,disable:bool)->R<()>{for(g,v)in nic_parse(old)?{let p=nic_class_path(&g)?;if read_reg(true,&p,"PnPCapabilities")?!=v{return Err("Адаптер изменён после снимка".into())}write_reg(true,&p,"PnPCapabilities",Some(pnp_target(v,disable)))?;}Ok(())}
fn pnp_restore(old:&str,disable:bool)->R<()>{let mut errors=vec![];for(g,v)in nic_parse(old)?{let r=(||{let p=nic_class_path(&g)?;let c=read_reg(true,&p,"PnPCapabilities")?;if c==v{Ok(())}else if c==Some(pnp_target(v,disable)){write_reg(true,&p,"PnPCapabilities",v)}else{Err("Адаптер изменён извне".into())}})();if let Err(e)=r{errors.push(format!("{g}: {e}"))}}if errors.is_empty(){Ok(())}else{Err(errors.join("; "))}}
fn bcd_read(name:&str)->R<String>{if !admin(){return Err("Нужен администратор для чтения BCD".into())}let o=command("bcdedit.exe",&["/enum","{current}"],false)?;for l in o.lines(){let mut p=l.split_whitespace();if p.next().is_some_and(|x|x.eq_ignore_ascii_case(name)){let v=p.next().ok_or("Нет значения BCD")?.to_lowercase();return match v.as_str(){"yes"|"да"|"true"|"1"=>Ok("1".into()),"no"|"нет"|"false"|"0"=>Ok("0".into()),_=>Err(format!("Неизвестное значение BCD: {v}"))}}}Ok("-".into())}
fn bcd_safe()->R<()>{
 let v=ps(r#"$b=Get-BitLockerVolume -MountPoint $env:SystemDrive -ErrorAction Stop; if($b.ProtectionStatus -eq 'Off' -and $b.VolumeStatus -eq 'FullyDecrypted'){'SAFE'}else{'BLOCK'}"#).map_err(|_|"Не удалось подтвердить, что системный диск полностью расшифрован. BCD не изменяется.".to_owned())?;
 if v.trim()!="SAFE"{return Err("BitLocker/шифрование включено или состояние неизвестно; BCD не изменяется.".into())}Ok(())
}
fn bcd_write(name:&str,v:&str)->R<()>{bcd_safe()?;match v{"-"=>{if bcd_read(name)?!="-" {command("bcdedit.exe",&["/deletevalue","{current}",name],false)?;}},"0"|"1"=>{command("bcdedit.exe",&["/set","{current}",name,if v=="1"{"Yes"}else{"No"}],false)?;},_=>return Err("Недопустимое значение BCD".into())}if bcd_read(name)?!=v{return Err("BCD не подтвердил запись".into())}Ok(())}
struct TxLock(HANDLE);
impl TxLock{fn take()->R<Self>{unsafe{let n:Vec<u16>="Local\\HopeWindowsToolkit-Transaction".encode_utf16().chain(Some(0)).collect();let h=CreateMutexW(null_mut(),0,n.as_ptr());if h.is_null(){return Err("Блокировка транзакции недоступна".into())}let r=WaitForSingleObject(h,0);if r!=WAIT_OBJECT_0&&r!=WAIT_ABANDONED{CloseHandle(h);return Err("Другая копия утилиты уже выполняет изменения".into())}Ok(Self(h))}}}
impl Drop for TxLock{fn drop(&mut self){unsafe{ReleaseMutex(self.0);CloseHandle(self.0);}}}
pub fn snapshot(t:&Tweak)->R<String>{match t.kind{
 Kind::Reg{machine,path,name,..}=>Ok(token(read_reg(machine,path,name)?)),
 Kind::Ac{sub,setting,..}|Kind::Dc{sub,setting,..}=>{let p=active()?;Ok(format!("{},{}",guidstr(&p),read_power(&p,sub,setting,matches!(t.kind,Kind::Dc{..}))?))},
 Kind::Bcd{name,..}=>bcd_read(name),Kind::Nic{name,..}=>nic_read(name),Kind::NicPnp{..}=>pnp_snapshot(),
 Kind::Plan(_)=>Ok(guidstr(&active()?)),
 Kind::Hibernate(_)=>hiber_snapshot()
}}
fn desired(t:&Tweak,s:&str)->R<bool>{Ok(match t.kind{
 Kind::Reg{value,..}=>untoken(s)?==Some(value)||(t.id=="diagnostic"&&untoken(s)?==Some(0)),
 Kind::Ac{value,..}|Kind::Dc{value,..}=>s.rsplit_once(',').ok_or("Неверная запись AC")?.1.parse::<u32>().map_err(err)?==value,
 Kind::Plan(p)=>s.eq_ignore_ascii_case(p)||(p==ULTIMATE&&s.eq_ignore_ascii_case(HOPE_ULTIMATE)),
 Kind::Bcd{value,..}=>s==if value{"1"}else{"0"},
 Kind::Nic{value,..}=>nic_parse(s)?.iter().all(|(_,v)|*v==Some(value)),Kind::NicPnp{disable}=>nic_parse(s)?.iter().all(|(_,v)|v.unwrap_or(0)==pnp_target(*v,disable)),
 Kind::Hibernate(v)=>{let(p,f,..)=parse_hiber(s)?;p==v&&(!v||f)}
})}
pub fn status(t:&Tweak)->String{match snapshot(t){Ok(s)=>{
 let label=if desired(t,&s).unwrap_or(false){"✓"}else{"○"};
 let v=match t.kind{Kind::Reg{..}=>if s=="-"{"не задано".into()}else{s},Kind::Ac{..}|Kind::Dc{..}=>s.split(',').last().unwrap_or("?").to_owned(),Kind::Bcd{..}=>if s=="-"{"по умолчанию".into()}else{s},Kind::Nic{..}|Kind::NicPnp{..}=>format!("NIC: {}",nic_parse(&s).map(|v|v.len()).unwrap_or(0)),Kind::Plan(_)=>if label=="✓"{"активна".into()}else{"другая схема".into()},Kind::Hibernate(_)=>parse_hiber(&s).map(|(p,f,..)|if !p{"выкл."}else if f{"полная"}else{"сокращённая"}.to_owned()).unwrap_or(s)};
 format!("{label} {v}")
 },Err(_)=>"— недоступно".into()}}
fn perform(t:&Tweak,before:&str)->R<()>{match t.kind{
 Kind::Reg{machine,path,name,value}=>write_reg(machine,path,name,Some(value)),
 Kind::Ac{sub,setting,value}|Kind::Dc{sub,setting,value}=>{let (p,_)=before.split_once(',').ok_or("Неверная запись питания")?;write_power(&guid(p)?,sub,setting,value,matches!(t.kind,Kind::Dc{..}))},
 Kind::Bcd{name,value}=>bcd_write(name,if value{"1"}else{"0"}),Kind::Nic{name,value}=>nic_apply(name,value,before),Kind::NicPnp{disable}=>pnp_apply(before,disable),
 Kind::Plan(p)=>set_plan(p),
 Kind::Hibernate(v)=>set_hiber(v)
}}
fn restore(t:&Tweak,before:&str)->R<()>{match t.kind{
 Kind::Reg{machine,path,name,..}=>write_reg(machine,path,name,untoken(before)?),
 Kind::Ac{sub,setting,..}|Kind::Dc{sub,setting,..}=>{let (p,v)=before.split_once(',').ok_or("Неверная запись питания")?;write_power(&guid(p)?,sub,setting,v.parse().map_err(err)?,matches!(t.kind,Kind::Dc{..}))},
 Kind::Bcd{name,..}=>bcd_write(name,before),Kind::Nic{name,value}=>nic_restore(name,value,before),Kind::NicPnp{disable}=>pnp_restore(before,disable),
 Kind::Plan(_)=>choose_plan(before),
 Kind::Hibernate(_)=>restore_hiber(before)
}}
pub fn backup_dir()->R<PathBuf>{Ok(PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("Нет LOCALAPPDATA")?).join("HopeWindowsToolkit").join("rollback"))}
fn files()->R<Vec<PathBuf>>{let p=backup_dir()?;if !p.exists(){return Ok(vec![])}let mut v=vec![];for e in fs::read_dir(p).map_err(err)?{let e=e.map_err(err)?;if e.file_type().map_err(err)?.is_file()&&e.file_name().to_string_lossy().starts_with("batch-")&&e.path().extension().is_some_and(|e|e=="undo"){v.push(e.path())}}v.sort();Ok(v)}
pub fn pending_count()->usize{files().map(|v|v.len()).unwrap_or(0)}
fn read_batch(path:&Path)->R<Vec<(&'static Tweak,String)>>{let b=fs::read_to_string(path).map_err(err)?;if b.len()>65536{return Err("Неверный размер журнала".into())}let mut lines=b.lines();if lines.next()!=Some("HOPE-WINDOWS-UNDO-1"){return Err("Неверный формат журнала".into())}
 let mut v=vec![];for l in lines{let (id,old)=l.split_once('\t').ok_or("Повреждённая строка журнала")?;let t=catalog::lookup(id).ok_or("Неизвестный параметр в журнале")?;if v.iter().any(|(t2,_):&(&Tweak,String)|t2.id==id){return Err("Дублирование записи".into())}validate_snapshot(t,old)?;v.push((t,old.to_owned()));}Ok(v)}
fn validate_snapshot(t:&Tweak,s:&str)->R<()>{match t.kind{
 Kind::Reg{..}=>{untoken(s)?;},
 Kind::Ac{..}|Kind::Dc{..}=>{let(p,v)=s.split_once(',').ok_or("Нет схемы AC")?;guid(p)?;v.parse::<u32>().map_err(err)?;},
 Kind::Plan(_)=>{guid(s)?;},
 Kind::Bcd{..}=>{if !["-","0","1"].contains(&s){return Err("Неверное значение BCD".into())}},Kind::Nic{..}|Kind::NicPnp{..}=>{nic_parse(s)?;},
 Kind::Hibernate(_)=>{parse_hiber(s)?;}
 }Ok(())}
pub fn apply(ids:&[usize])->R<String>{
 let _lock=TxLock::take()?;
 catalog::validate(ids)?;
 if ids.is_empty(){return Err("Ничего не выбрано".into())}
 if ids.iter().any(|i|TWEAKS[*i].admin())&&!admin(){return Err("Выбраны параметры, требующие запуска с правами администратора. Ничего не изменено.".into())}
 let mut snapshots=Vec::new();
 for &i in ids{let t=&TWEAKS[i];if matches!(t.kind,Kind::Bcd{..}){bcd_safe()?;}let old=snapshot(t).map_err(|e|format!("{}: {e}. Ничего не изменено.",t.name))?;
 if desired(t,&old)?{continue}validate_snapshot(t,&old)?;
 if let Kind::Hibernate(_)=t.kind{let(p,full,size,_)=parse_hiber(&old)?;if p&&full&&size.is_some_and(|s|s>0&&s<50&&s!=40){return Err("Нестандартный старый размер гибернации. Операция не начата.".into())}}
 snapshots.push((t,old));}
 if snapshots.is_empty(){return Ok("Все выбранные параметры уже установлены.".into())}
 let dir=backup_dir()?;fs::create_dir_all(&dir).map_err(err)?;
 let ts=SystemTime::now().duration_since(UNIX_EPOCH).map_err(err)?.as_millis();
 let file=dir.join(format!("batch-{ts:016}-{}.undo",std::process::id()));
 let mut j=OpenOptions::new().create_new(true).write(true).open(&file).map_err(err)?;
 writeln!(j,"HOPE-WINDOWS-UNDO-1").map_err(err)?;j.sync_all().map_err(err)?;
 let mut successful=0;let mut log=String::new();
 for (t,old) in snapshots{
   if snapshot(t).is_ok_and(|s|s==old){
      writeln!(j,"{}\t{}",t.id,old).map_err(err)?;j.sync_all().map_err(err)?;
      match perform(t,&old){Ok(())=>{successful+=1;log+=&format!("✓ {}\n",t.name);},Err(e)=>{log+=&format!("✗ {}: {e}\nОстановлено. Журнал отката сохранён.\n",t.name);break}}
   }else{log+=&format!("✗ {}: состояние изменилось после проверки. Остановлено.\n",t.name);break}
 }
 Ok(format!("Изменено: {successful}. Журнал: {}\n{log}\nПерезапуск приложений или системы может понадобиться; автоматической перезагрузки нет.",file.display()))
}
pub fn undo()->R<String>{
 let _lock=TxLock::take()?;
 let file=files()?.pop().ok_or("Нет сохранённых пакетов отката")?;
 let records=read_batch(&file)?;
 if records.iter().any(|(t,_)|t.admin())&&!admin(){return Err("Для отката требуется администратор. Ничего не изменено.".into())}
 let mut log=String::new();let mut ok=0;let mut failed=false;
 // Do not change unrelated values if another tool or user has edited them.
 for (t,old) in records.iter().rev(){
   let current=match t.kind{Kind::Ac{sub,setting,..}|Kind::Dc{sub,setting,..}=>{let (p,_)=old.split_once(',').ok_or("Нет схемы")?;read_power(&guid(p)?,sub,setting,matches!(t.kind,Kind::Dc{..})).map(|v|format!("{p},{v}"))},Kind::Nic{name,..}=>nic_current(name,old),Kind::NicPnp{..}=>pnp_current(old),_=>snapshot(t)};
   match current{
     Ok(s) if &s==old=>{ok+=1;log+=&format!("✓ {} (уже исходное)\n",t.name);},
     Ok(s) if desired(t,&s).unwrap_or(false)||matches!(t.kind,Kind::Hibernate(_)|Kind::Nic{..}|Kind::NicPnp{..})=>{
      match restore(t,old){Ok(())=>{ok+=1;log+=&format!("✓ {}\n",t.name);},Err(e)=>{failed=true;log+=&format!("✗ {}: {e}\n",t.name)}}
     },
     Ok(_)=>{failed=true;log+=&format!("! {} изменён извне; пропущен во избежание перезаписи.\n",t.name)},
     Err(e)=>{failed=true;log+=&format!("✗ {}: {e}\n",t.name)}
   }
 }
 if !failed{fs::rename(&file,file.with_extension("restored")).map_err(err)?;}
 Ok(format!("Откат: {ok}/{}.\n{log}{}",records.len(),if failed{"Журнал оставлен для повторной попытки."}else{"Журнал отмечен восстановленным."}))
}
pub struct Cpu{old:Option<(u64,u64)>}
impl Cpu{pub fn new()->Self{Self{old:None}} pub fn sample(&mut self)->Option<u32>{unsafe{let mut a:FILETIME=std::mem::zeroed();let mut b=a;let mut c=a;if GetSystemTimes(&mut a,&mut b,&mut c)==0{return None}
 let n=|v:FILETIME|((v.dwHighDateTime as u64)<<32)|v.dwLowDateTime as u64;
 let idle=n(a);let total=n(b)+n(c);let last=self.old.replace((idle,total));last.and_then(|(i,t)|{let d=total.saturating_sub(t);if d==0{None}else{Some((100*(d.saturating_sub(idle.saturating_sub(i)))/d) as u32)}})}}}
pub fn live(cpu:&mut Cpu)->String{
 unsafe{let mut mem:MEMORYSTATUSEX=std::mem::zeroed();mem.dwLength=std::mem::size_of::<MEMORYSTATUSEX>() as u32;let ram=if GlobalMemoryStatusEx(&mut mem)!=0{format!("{:.1}/{:.1} ГиБ · {}%",(mem.ullTotalPhys-mem.ullAvailPhys) as f64/1073741824.,mem.ullTotalPhys as f64/1073741824.,mem.dwMemoryLoad)}else{"—".into()};
 let mut free=0u64;let mut total=0u64;let drive:Vec<u16>=std::env::var("SystemDrive").unwrap_or_else(|_|"C:".into()).chars().chain(['\\','\0']).map(|c|c as u16).collect();
 let disk=if GetDiskFreeSpaceExW(drive.as_ptr(),&mut free,&mut total,null_mut())!=0{format!("{:.0}/{:.0} ГиБ свободно",free as f64/1073741824.,total as f64/1073741824.)}else{"—".into()};
 format!("CPU {}    |    RAM {}    |    Диск {}    |    Uptime {:.1} ч",cpu.sample().map(|v|format!("{v}%")).unwrap_or("…".into()),ram,disk,GetTickCount64() as f64/3600000.)
 }}
pub fn audit()->R<String>{ps(r#"
'=== WINDOWS ==='
Get-CimInstance Win32_OperatingSystem | Select-Object Caption,Version,BuildNumber,LastBootUpTime | Format-List | Out-String
'=== CPU / GPU ==='
Get-CimInstance Win32_Processor | Select-Object Name,NumberOfCores,NumberOfLogicalProcessors | Format-Table -AutoSize | Out-String
Get-CimInstance Win32_VideoController | Select-Object Name,DriverVersion | Format-Table -AutoSize | Out-String
'=== DISKS ==='
Get-Volume | Where-Object DriveLetter | Select-Object DriveLetter,FileSystem,HealthStatus,@{n='FreeGiB';e={[math]::Round($_.SizeRemaining/1GB,1)}},@{n='TotalGiB';e={[math]::Round($_.Size/1GB,1)}} | Format-Table -AutoSize | Out-String
try {Get-PhysicalDisk | Select-Object FriendlyName,MediaType,HealthStatus,OperationalStatus | Format-Table -AutoSize | Out-String} catch { $_.Exception.Message }
try {Get-PhysicalDisk | ForEach-Object {$d=$_; try {$d | Get-StorageReliabilityCounter | Select-Object @{n='Disk';e={$d.FriendlyName}},Temperature,Wear,ReadErrorsTotal,ReadErrorsUncorrected,PowerOnHours} catch { "SMART unavailable: $($d.FriendlyName)" }} | Format-Table -AutoSize | Out-String} catch {$_.Exception.Message}
'=== DEFENDER / FIREWALL ==='
try {Get-MpComputerStatus | Select-Object AntivirusEnabled,RealTimeProtectionEnabled,AntivirusSignatureVersion,IsTamperProtected | Format-List | Out-String} catch {$_.Exception.Message}
try {Get-NetFirewallProfile | Select-Object Name,Enabled | Format-Table -AutoSize | Out-String} catch {$_.Exception.Message}
'=== NETWORK ==='
Get-NetAdapter | Select-Object Name,Status,LinkSpeed | Format-Table -AutoSize | Out-String
Get-NetTCPSetting | Select-Object SettingName,AutoTuningLevelLocal,CongestionProvider | Format-Table -AutoSize | Out-String
'=== POWER ==='
& "$env:SystemRoot\System32\powercfg.exe" /getactivescheme
& "$env:SystemRoot\System32\powercfg.exe" /a
'=== GPU ACTIVITY / VRAM ==='
try {Get-CimInstance Win32_PerfFormattedData_GPUPerformanceCounters_GPUAdapterMemory | Select-Object Name,@{n='DedicatedGiB';e={[math]::Round($_.DedicatedUsage/1GB,2)}},@{n='SharedGiB';e={[math]::Round($_.SharedUsage/1GB,2)}} | Format-Table -AutoSize | Out-String}catch{'GPU performance counters unavailable'}
try {$eng=Get-CimInstance Win32_PerfFormattedData_GPUPerformanceCounters_GPUEngine | Sort-Object UtilizationPercentage -Descending | Select-Object -First 5 Name,UtilizationPercentage; $eng | Format-Table -AutoSize | Out-String}catch{'GPU engine counters unavailable'}
$nv=Join-Path $env:SystemRoot 'System32\nvidia-smi.exe'; if(Test-Path -LiteralPath $nv){& $nv --query-gpu=name,temperature.gpu,utilization.gpu,memory.used,memory.total --format=csv}
'=== TRIM ==='
& "$env:SystemRoot\System32\fsutil.exe" behavior query DisableDeleteNotify
"#)}
pub fn latency()->R<String>{ps(r#"
'=== Local network: default IPv4 gateway (no external ping) ==='
$r=Get-NetRoute -AddressFamily IPv4 -DestinationPrefix '0.0.0.0/0' | Where-Object NextHop -ne '0.0.0.0' | Sort-Object RouteMetric | Select-Object -First 1
if($r){ $p=Test-Connection -ComputerName $r.NextHop -Count 4 -ErrorAction SilentlyContinue; if($p){$p | Select-Object Address,ResponseTime | Format-Table -AutoSize | Out-String}else{'Gateway did not respond; ICMP may be blocked.'}}else{'No IPv4 gateway found.'}
'=== Disk activity: read-only counters, three samples ==='
try {
 $a=Get-CimInstance Win32_PerfRawData_PerfDisk_PhysicalDisk
 Start-Sleep -Seconds 2
 $b=Get-CimInstance Win32_PerfRawData_PerfDisk_PhysicalDisk
 $rows=foreach($x in $b){
   $y=$a | Where-Object Name -eq $x.Name | Select-Object -First 1
   if($y -and $x.Frequency_PerfTime -gt 0){
     $reads=[double]$x.AvgDisksecPerRead_Base-[double]$y.AvgDisksecPerRead_Base
     $writes=[double]$x.AvgDisksecPerWrite_Base-[double]$y.AvgDisksecPerWrite_Base
     $readMs=if($reads -gt 0){[math]::Round(1000*([double]$x.AvgDisksecPerRead-[double]$y.AvgDisksecPerRead)/($x.Frequency_PerfTime*$reads),3)}else{'idle'}
     $writeMs=if($writes -gt 0){[math]::Round(1000*([double]$x.AvgDisksecPerWrite-[double]$y.AvgDisksecPerWrite)/($x.Frequency_PerfTime*$writes),3)}else{'idle'}
     [pscustomobject]@{Disk=$x.Name;Reads=$reads;Writes=$writes;ReadMs=$readMs;WriteMs=$writeMs;Queue=$x.CurrentDiskQueueLength}
   }
 }
 $rows | Format-Table -AutoSize | Out-String
}catch { 'Counters unavailable (administrator may be required): ' + $_.Exception.Message }
'=== Network throughput (instantaneous) ==='
try {Get-CimInstance Win32_PerfFormattedData_Tcpip_NetworkInterface | Select-Object Name,@{n='RxKiB/s';e={[math]::Round($_.BytesReceivedPersec/1KB,1)}},@{n='TxKiB/s';e={[math]::Round($_.BytesSentPersec/1KB,1)}} | Format-Table -AutoSize | Out-String}catch{$_.Exception.Message}
'Latency during actual workload, not a synthetic disk benchmark. Idle means no I/O. No files written.'
"#)}
pub fn internet_ping()->R<String>{ps(r#"Test-Connection -ComputerName '1.1.1.1' -Count 5 -ErrorAction Continue | Select-Object Address,ResponseTime | Format-Table -AutoSize | Out-String"#)}
pub fn power_report()->R<String>{let mut out=String::new();for a in [vec!["/list"],vec!["/getactivescheme"],vec!["/a"],vec!["/lastwake"],vec!["/waketimers"],vec!["/requests"],vec!["/devicequery","wake_armed"]]{out+=&format!("=== powercfg {} ===\n{}\n",a.join(" "),command("powercfg.exe",&a,false).unwrap_or_else(|e|e))}Ok(out)}
pub fn energy_report()->R<String>{if !admin(){return Err("Проверка энергоэффективности требует администратора.".into())}let p=backup_dir()?.parent().ok_or("Нет папки")?.join("reports");fs::create_dir_all(&p).map_err(err)?;let path=p.join(format!("energy-{}.html",SystemTime::now().duration_since(UNIX_EPOCH).map_err(err)?.as_secs()));let p=path.to_string_lossy();let r=command("powercfg.exe",&["/energy","/duration","60","/output",&p],false);match r{Ok(s)=>Ok(format!("{s}\n{p}")),Err(e)=>Err(e)}}
pub fn save_report(text:&str)->R<PathBuf>{let p=backup_dir()?.parent().ok_or("Нет папки")?.join("reports");fs::create_dir_all(&p).map_err(err)?;let path=p.join(format!("report-{}.txt",SystemTime::now().duration_since(UNIX_EPOCH).map_err(err)?.as_millis()));fs::write(&path,text).map_err(err)?;Ok(path)}
pub fn integrity()->R<String>{if !admin(){return Err("Для проверки системных файлов нужен администратор.".into())}let mut s=String::new();for (exe,args) in [("dism.exe",vec!["/Online","/Cleanup-Image","/ScanHealth"]),("sfc.exe",vec!["/verifyonly"]),("chkdsk.exe",vec!["C:","/scan"])]{s+=&format!("=== {exe} ===\n{}\n",command(exe,&args,false).unwrap_or_else(|e|e));}Ok(s)}
pub fn read_only_cli()->String{let mut s=String::new();for t in TWEAKS{s+=&format!("{} {}: {}\n",t.id,t.name,status(t));}s}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn ids_and_guids(){let mut ids=std::collections::BTreeSet::new();for t in TWEAKS{assert!(ids.insert(t.id));match t.kind{Kind::Ac{sub,setting,..}|Kind::Dc{sub,setting,..}=>{assert_eq!(guidstr(&guid(sub).unwrap()),sub);assert_eq!(guidstr(&guid(setting).unwrap()),setting)},Kind::Plan(p)=>assert_eq!(guidstr(&guid(p).unwrap()),p),_=>{}}}assert!(guid("not-guid").is_err())}
 #[test]fn conflicts(){let ix=|k|TWEAKS.iter().position(|t|t.id==k).unwrap();for(a,b)in[("hags_on","hags_off"),("balanced","performance"),("hibernate_on","hibernate_off"),("balanced","pcie"),("hibernate_off","fastboot")]{assert!(catalog::validate(&[ix(a),ix(b)]).is_err())}assert!(catalog::validate(&[ix("game_mode"),ix("delivery")]).is_ok())}
 #[test]fn journal_parser(){for t in TWEAKS{match t.kind{Kind::Reg{..}=>{assert!(validate_snapshot(t,"-").is_ok());assert!(validate_snapshot(t,"1").is_ok());assert!(validate_snapshot(t,"junk").is_err())},Kind::Ac{..}|Kind::Dc{..}=>assert!(validate_snapshot(t,"381b4222-f694-41f0-9685-ff5bb260df2e,0").is_ok()),Kind::Bcd{..}=>{assert!(validate_snapshot(t,"1").is_ok());assert!(validate_snapshot(t,"bad").is_err())},Kind::Nic{..}|Kind::NicPnp{..}=>{assert!(validate_snapshot(t,"381b4222-f694-41f0-9685-ff5bb260df2e:-").is_ok());assert!(validate_snapshot(t,"bad").is_err())},Kind::Plan(_)=>assert!(validate_snapshot(t,"381b4222-f694-41f0-9685-ff5bb260df2e").is_ok()),Kind::Hibernate(_)=>{assert!(validate_snapshot(t,"1,1,50,0").is_ok());assert!(validate_snapshot(t,"1,1,999,0").is_err());}}}}
 #[test]fn nic_snapshot_validation(){assert!(nic_parse("381b4222-f694-41f0-9685-ff5bb260df2e:-,381b4222-f694-41f0-9685-ff5bb260df2e:1").is_err());assert!(nic_parse("bad:1").is_err());assert_eq!(nic_parse("381b4222-f694-41f0-9685-ff5bb260df2e:-").unwrap()[0].1,None);}
 #[test]fn guard_telemetry_floor(){let t=catalog::lookup("diagnostic").unwrap();assert!(desired(t,"0").unwrap());assert!(desired(t,"1").unwrap());assert!(!desired(t,"3").unwrap());}
 #[test]fn journal_file(){let p=std::env::temp_dir().join(format!("hope-toolkit-test-{}.undo",std::process::id()));fs::write(&p,"HOPE-WINDOWS-UNDO-1\nadvertising\t-\n").unwrap();let r=read_batch(&p).unwrap();assert_eq!(r.len(),1);assert_eq!(r[0].0.id,"advertising");assert_eq!(r[0].1,"-");fs::write(&p,"HOPE-WINDOWS-UNDO-1\nunknown\t100\n").unwrap();assert!(read_batch(&p).is_err());fs::remove_file(p).unwrap();}
 #[test]fn isolated_registry_roundtrip(){let path=format!("Software\\HopeWindowsToolkit\\SelfTest-{}",std::process::id());let name="Test";assert!(read_reg(false,&path,name).unwrap().is_none());write_reg(false,&path,name,Some(1234)).unwrap();assert_eq!(read_reg(false,&path,name).unwrap(),Some(1234));write_reg(false,&path,name,None).unwrap();assert!(read_reg(false,&path,name).unwrap().is_none());root(false).delete_subkey(&path).unwrap();}
}

// Targeted cleanup: never traverse reparse points, never remove directories,
// only old files inside specifically named disposable caches. Nothing is
// touched until UI confirmation; the user is told cleanup has no undo.
use std::os::windows::fs::MetadataExt;
fn cache_targets()->R<Vec<(String,PathBuf,bool)>>{let local=PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("Нет LOCALAPPDATA")?);
 Ok(vec![
 ("DirectX shader cache".into(),local.join("D3DSCache"),false),
 ("NVIDIA DXCache".into(),local.join(r"NVIDIA\DXCache"),false),
 ("NVIDIA GLCache".into(),local.join(r"NVIDIA\GLCache"),false),
 ("NVIDIA legacy cache".into(),local.join(r"NVIDIA Corporation\NV_Cache"),false),
 ("Пользовательские старые .tmp".into(),local.join("Temp"),true)
 ])}
fn visit(root:&Path,now:SystemTime,tmp_only:bool,delete:bool)->R<(u64,u64,u64,u64)>{
 let md=match fs::symlink_metadata(root){Ok(m)=>m,Err(e) if e.kind()==io::ErrorKind::NotFound=>return Ok((0,0,0,0)),Err(e)=>return Err(err(e))};
 if !md.is_dir()||md.file_attributes()&0x400!=0{return Err("Папка не обычный каталог или является точкой перенаправления".into())}
 let canonical=fs::canonicalize(root).map_err(err)?;
 let local=fs::canonicalize(PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("Нет LOCALAPPDATA")?)).map_err(err)?;
 if !canonical.starts_with(&local)||canonical==local{return Err("Каталог вне LOCALAPPDATA".into())}
 let mut stack=vec![root.to_owned()];let mut bytes=0u64;let mut files=0u64;let mut removed=0u64;let mut skipped=0u64;
 while let Some(dir)=stack.pop(){
   let current=match fs::canonicalize(&dir){Ok(p) if p.starts_with(&canonical)=>p,_=>{skipped+=1;continue}};
   let dm=match fs::symlink_metadata(&dir){Ok(m) if m.is_dir()&&m.file_attributes()&0x400==0=>m,_=>{skipped+=1;continue}};let _=dm;
   let it=match fs::read_dir(&current){Ok(i)=>i,Err(_)=>{skipped+=1;continue}};
   for ent in it{let ent=match ent{Ok(e)=>e,Err(_)=>{skipped+=1;continue}};let p=ent.path();let m=match fs::symlink_metadata(&p){Ok(m)=>m,Err(_)=>{skipped+=1;continue}};
     if m.file_attributes()&0x400!=0{skipped+=1;continue}
     if m.is_dir(){stack.push(p);continue}
     if !m.is_file()||tmp_only&&!p.extension().is_some_and(|x|x.to_string_lossy().eq_ignore_ascii_case("tmp")){continue}
     if m.modified().ok().and_then(|t|now.duration_since(t).ok()).is_none_or(|a|a.as_secs()<7*24*3600){continue}
     let final_path=match fs::canonicalize(&p){Ok(p) if p.starts_with(&canonical)&&p!=canonical=>p,_=>{skipped+=1;continue}};
     files+=1;bytes+=m.len();
     if delete{match fs::remove_file(&final_path){Ok(())=>removed+=m.len(),Err(_)=>skipped+=1}}
   }
 }
 Ok((files,bytes,removed,skipped))
}
pub fn cleanup(delete:bool)->R<String>{
 if delete&&admin(){return Err("Не выполняйте очистку пользовательских кэшей с повышенными правами.".into())}
 let _lock=TxLock::take()?;let mut out=String::new();let now=SystemTime::now();let mut total=0;let mut freed=0;
 for(n,p,tmp)in cache_targets()?{match visit(&p,now,tmp,delete){Ok((count,bytes,removed,skip))=>{out+=&format!("{n}: {count} файлов, {:.1} МиБ; {}пропущено {skip}\n",bytes as f64/1048576.,if delete{format!("освобождено {:.1} МиБ; ",removed as f64/1048576.)}else{String::new()});total+=bytes;freed+=removed;},Err(e)=>out+=&format!("{n}: {e}\n")}}
 Ok(format!("{}\n{out}\n{} {:.1} МиБ. Системные файлы, Prefetch, загрузки, игры, чужие каталоги и новые файлы не удаляются.",if delete{"Очистка завершена. КЭШ НЕ ВОССТАНАВЛИВАЕТСЯ."}else{"Анализ, ничего не удалено. Файлы старше 7 суток."},if delete{"Освобождено:"}else{"Кандидатов:"},if delete{freed}else{total} as f64/1048576.))
}


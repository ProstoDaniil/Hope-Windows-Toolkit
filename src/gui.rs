use crate::{catalog::{self,TWEAKS},engine};
use std::{ptr::{null,null_mut},os::windows::ffi::OsStrExt,sync::mpsc::{self,Receiver},thread};
use windows_sys::Win32::{Foundation::*,Graphics::{Gdi::*,Dwm::DwmSetWindowAttribute},System::LibraryLoader::GetModuleHandleW,UI::{WindowsAndMessaging::*,Controls::*,HiDpi::GetDpiForSystem,Input::KeyboardAndMouse::EnableWindow,Shell::ShellExecuteW}};
const LIST:i32=100;const SAFE:i32=101;const CLEAR:i32=102;const APPLY:i32=103;const UNDO:i32=104;const ADMIN:i32=105;const SCAN:i32=106;const LATENCY:i32=107;const INTEGRITY:i32=108;const REFRESH:i32=109;
const WINRUST:i32=110;const COMPACT:i32=111;const UNIGET:i32=112;const STORAGE:i32=113;const PRIVACY:i32=114;const UPDATE:i32=115;const POWER:i32=116;const PORTFOLIO:i32=117;const BACKUP:i32=118;const NETWORK:i32=119;const SHOWPREVIEW:i32=120;const SEARCH:i32=121;const REPORT:i32=122;const LOCAL_LAT:i32=123;const INTERNET_LAT:i32=124;const PWR_REPORT:i32=125;const PWR_ENERGY:i32=126;const PWR_SETTINGS:i32=127;const CACHE_SCAN:i32=128;const CACHE_CLEAN:i32=129;const STORAGE_SETTINGS:i32=130;const PRESET_GAMES:i32=131;const PRESET_DESKTOP:i32=132;const PRESET_BATTERY:i32=133;const PRESET_SAFE:i32=134;const DRIVE_OPTIMIZE:i32=135;const CLEANMGR:i32=136;const POWER_CLASSIC:i32=137;const HOME:i32=200;const PAGE_PRIV:i32=201;const PAGE_GAME:i32=202;const PAGE_NET:i32=203;const PAGE_PWR:i32=204;const PAGE_SYS:i32=205;const PAGE_ADV:i32=206;const ADD_PLAN:i32=207;const DEL_PLAN:i32=208;
fn w(s:&str)->Vec<u16>{s.encode_utf16().chain(Some(0)).collect()}
fn rgb(r:u8,g:u8,b:u8)->u32{r as u32|(g as u32)<<8|(b as u32)<<16}
fn sc(n:i32,d:u32)->i32{(n as i64*d as i64/96) as i32}
unsafe fn txt(h:HWND)->String{let mut b=vec![0u16;GetWindowTextLengthW(h).max(0) as usize+1];let n=GetWindowTextW(h,b.as_mut_ptr(),b.len() as i32);String::from_utf16_lossy(&b[..n.max(0) as usize])}
unsafe fn set(h:HWND,s:&str){SetWindowTextW(h,w(&s.replace("\r\n","\n").replace('\r',"\n").replace('\n',"\r\n")).as_ptr());}
unsafe fn message(h:HWND,t:&str,s:&str,flags:u32)->i32{MessageBoxW(h,w(s).as_ptr(),w(t).as_ptr(),flags)}
unsafe fn font(h:i32,bold:bool,d:u32)->HFONT{CreateFontW(-sc(h,d),0,0,0,if bold{600}else{400},0,0,0,1,0,0,5,0,w("Segoe UI").as_ptr())}
unsafe fn ctrl(h:HWND,c:&str,l:&str,style:u32,ex:u32,id:i32,x:i32,y:i32,ww:i32,hh:i32,d:u32,f:HFONT)->HWND{
 let t=CreateWindowExW(ex,w(c).as_ptr(),w(l).as_ptr(),WS_CHILD|WS_VISIBLE|style,sc(x,d),sc(y,d),sc(ww,d),sc(hh,d),h,id as isize as HMENU,GetModuleHandleW(null()),null()); SendMessageW(t,WM_SETFONT,f as usize,1);t
}
struct State{h:HWND,list:HWND,detail:HWND,log:HWND,live:HWND,stat:HWND,apply:HWND,undo:HWND,admin:HWND,add:HWND,remove:HWND,section:HWND,page:i32,visible:Vec<usize>,chosen:std::collections::BTreeSet<usize>,buttons:Vec<HWND>,fonts:[HFONT;3],back:HBRUSH,field:HBRUSH,dpi:u32,values:Vec<String>,cpu:engine::Cpu,rx:Option<Receiver<Result<String,String>>>,busy:bool,admin_ok:bool}
unsafe fn label(h:HWND,id:i32,l:&str,x:i32,y:i32,ww:i32,hh:i32,d:u32,f:HFONT)->HWND{ctrl(h,"STATIC",l,0,0,id,x,y,ww,hh,d,f)}
unsafe fn build(h:HWND,d:u32)->Box<State>{
 let f=font(15,false,d);let big=font(30,true,d);let sem=font(16,true,d);
 let lbl=|id,l,x,y,ww,hh,ff|label(h,id,l,x,y,ww,hh,d,ff);
 let btn=|id,l,x,y,ww,hh|ctrl(h,"BUTTON",l,WS_TABSTOP|BS_OWNERDRAW as u32,0,id,x,y,ww,hh,d,f);
 lbl(501,"HOPE  /  WINDOWS TOOLKIT",22,13,710,42,big);
 lbl(502,"0.1.0  ·  WINDOWS 11  ·  ЛОКАЛЬНО  ·  БЕЗ ФОНОВОЙ СЛУЖБЫ",25,55,760,22,sem);
 let admin_ok=engine::admin();
 let admin=btn(ADMIN,if admin_ok{"✓ Администратор"}else{"Права администратора…"},790,22,244,36);
 let live=lbl(503,"Измерение CPU и памяти…",25,89,1010,25,sem);
 let home=btn(HOME,"Главная",22,126,126,36);
 let priv_btn=btn(PAGE_PRIV,"Приватность",155,126,144,36);
 let sys_btn=btn(PAGE_SYS,"Система",306,126,126,36);
 let game_btn=btn(PAGE_GAME,"Игры",439,126,107,36);
 let net_btn=btn(PAGE_NET,"Сеть",553,126,106,36);
 let pwr_btn=btn(PAGE_PWR,"Электропитание",666,126,181,36);
 let adv_btn=btn(PAGE_ADV,"Расширенные",854,126,180,36);
 let section=lbl(504,"РЕКОМЕНДУЕМЫЕ НАСТРОЙКИ",24,180,350,28,sem);
 let search=ctrl(h,"EDIT","",WS_TABSTOP|ES_AUTOHSCROLL as u32,WS_EX_CLIENTEDGE,SEARCH,365,174,304,29,d,f);SendMessageW(search,EM_SETCUEBANNER,0,w("Поиск в разделе…").as_ptr() as isize);
 lbl(505,"ЧТО ИЗМЕНИТСЯ",682,180,350,25,sem);
 let list=ctrl(h,"LISTBOX","",WS_TABSTOP|WS_VSCROLL|LBS_NOTIFY as u32|LBS_OWNERDRAWFIXED as u32|LBS_HASSTRINGS as u32|LBS_NOINTEGRALHEIGHT as u32,WS_EX_CLIENTEDGE,LIST,22,209,647,280,d,f);
 SendMessageW(list,LB_SETITEMHEIGHT,0,sc(42,d) as isize);
 let values:Vec<_>=TWEAKS.iter().map(engine::status).collect();
 let detail=ctrl(h,"EDIT","Выберите настройку, чтобы увидеть объяснение. Система не меняется автоматически.",ES_MULTILINE as u32|ES_READONLY as u32|ES_AUTOVSCROLL as u32|WS_VSCROLL,WS_EX_CLIENTEDGE,0,682,209,352,174,d,f);
 lbl(506,"ЖУРНАЛ",682,393,125,24,sem);let report=btn(REPORT,"Открыть отчёт",826,387,208,29);
 let log=ctrl(h,"EDIT","Настройки не менялись.\r\nДобавьте нужные пункты в план или выберите готовый набор. Затем проверьте и примените план.",ES_MULTILINE as u32|ES_READONLY as u32|ES_AUTOVSCROLL as u32|WS_VSCROLL,WS_EX_CLIENTEDGE,0,682,420,352,143,d,f);
 SendMessageW(log,EM_SETLIMITTEXT,1000000,0);
 let add=btn(ADD_PLAN,"Добавить в план",22,496,174,32);
 let remove=btn(DEL_PLAN,"Убрать из плана",203,496,168,32);
 let safe=btn(SAFE,"✓ Готовые наборы",378,496,160,32);
 let refresh=btn(REFRESH,"Обновить статус",545,496,124,32);
 let clear=btn(CLEAR,"Очистить план",22,535,174,34);
 let preview=btn(SHOWPREVIEW,"Посмотреть план",203,535,168,34);
 let apply=btn(APPLY,"Применить план",378,535,160,34);
 let undo=btn(UNDO,"Откат",545,535,124,34);
 let stat=lbl(507,"Готово",23,578,1010,26,sem);
 lbl(508,"ДИАГНОСТИКА",23,603,220,24,sem);
 let scan=btn(SCAN,"Проверить систему",22,631,181,34);
 let latency=btn(LATENCY,"Сеть / диски",210,631,141,34);
 let integrity=btn(INTEGRITY,"SFC / DISM / CHKDSK",358,631,185,34);
 let power=btn(POWER,"Электропитание",550,631,153,34);
 let network=btn(NETWORK,"Сеть Windows",710,631,153,34);
 let backup=btn(BACKUP,"Журналы отката",870,631,164,34);
 lbl(509,"ПОЛЕЗНЫЕ ИНСТРУМЕНТЫ  •  официальные страницы",23,678,800,24,sem);
 let winrust=btn(WINRUST,"WinRust",22,704,121,34);
 let compact=btn(COMPACT,"CompactGUI",150,704,125,34);
 let uniget=btn(UNIGET,"UniGetUI",282,704,120,34);
 let storage=btn(STORAGE,"Хранилище",409,704,135,34);
 let privacy=btn(PRIVACY,"Приватность",551,704,128,34);
 let update_btn=btn(UPDATE,"Центр обновлений",686,704,174,34);
 let portfolio=btn(PORTFOLIO,"Vulkanizer Pro",867,704,167,34);
 let dark=1i32;DwmSetWindowAttribute(h,20,(&dark as *const i32).cast(),4);
 let t=w("DarkMode_Explorer");for c in [list,detail,log,search]{SetWindowTheme(c,t.as_ptr(),null());}
 let mut s=Box::new(State{h,list,detail,log,live,stat,apply,undo,admin,add,remove,section,page:HOME,visible:vec![],chosen:std::collections::BTreeSet::new(),buttons:vec![home,priv_btn,sys_btn,game_btn,net_btn,pwr_btn,adv_btn,add,remove,safe,clear,refresh,preview,apply,undo,admin,scan,latency,integrity,power,network,backup,winrust,compact,uniget,storage,privacy,update_btn,portfolio,report],fonts:[f,big,sem],back:CreateSolidBrush(rgb(16,21,30)),field:CreateSolidBrush(rgb(24,33,45)),dpi:d,values,cpu:engine::Cpu::new(),rx:None,busy:false,admin_ok});set_page(&mut s,HOME);s
}
fn in_page(t:&catalog::Tweak,p:i32)->bool{match p{
 HOME=>t.recommended,
 PAGE_PRIV=>t.group=="Приватность",
 PAGE_SYS=>["Интерфейс","Диски","Устройства"].contains(&t.group),
 PAGE_GAME=>t.group=="Игры"&&!t.id.starts_with("hags_"),
 PAGE_NET=>t.group=="Сеть",
 PAGE_PWR=>["Питание","Батарея"].contains(&t.group),
 PAGE_ADV=>t.group.contains("опыт")||t.id.starts_with("hags_"),
 _=>false
}}
unsafe fn set_page(s:&mut State,page:i32){
 s.page=page;s.visible=TWEAKS.iter().enumerate().filter(|(_,t)|in_page(t,page)).map(|(i,_)|i).collect();
 SendMessageW(s.list,LB_RESETCONTENT,0,0);
 for &i in &s.visible{SendMessageW(s.list,LB_ADDSTRING,0,w(TWEAKS[i].name).as_ptr() as isize);}
 if !s.visible.is_empty(){SendMessageW(s.list,LB_SETCURSEL,0,0);}
 set(s.section,match page{HOME=>"РЕКОМЕНДУЕМЫЕ НАСТРОЙКИ",PAGE_PRIV=>"РЕКЛАМА И ДИАГНОСТИКА",PAGE_SYS=>"СИСТЕМА, ДИСКИ И USB",PAGE_GAME=>"ИГРОВЫЕ НАСТРОЙКИ",PAGE_NET=>"СЕТЬ И ОБНОВЛЕНИЯ",PAGE_PWR=>"ПИТАНИЕ, СОН, ЭКРАН",_=>"РАСШИРЕННЫЕ НАСТРОЙКИ"});
 for id in HOME..=PAGE_ADV{InvalidateRect(GetDlgItem(s.h,id),null(),1);}
 update(s);detail(s);
}
unsafe fn selected(s:&State)->Vec<usize>{s.chosen.iter().copied().collect()}
unsafe fn current(s:&State)->Option<usize>{let row=SendMessageW(s.list,LB_GETCURSEL,0,0);if row<0{None}else{s.visible.get(row as usize).copied()}}
unsafe fn update(s:&mut State){let n=s.chosen.len();let count=engine::pending_count();EnableWindow(s.apply,(!s.busy&&n>0) as i32);EnableWindow(s.undo,(!s.busy&&count>0) as i32);EnableWindow(s.admin,(!s.busy&&!s.admin_ok) as i32);
 let cur=current(s);EnableWindow(s.add,(!s.busy&&cur.is_some_and(|i|!s.chosen.contains(&i))) as i32);EnableWindow(s.remove,(!s.busy&&cur.is_some_and(|i|s.chosen.contains(&i))) as i32);
 set(s.apply,&format!("Применить ({n})"));set(s.stat,&format!("В плане: {n}  ·  Пакетов отката: {count}  ·  {}",if s.admin_ok{"Администратор"}else{"Обычный режим, админ-настройки требуют повышения прав"}));set(s.live,&engine::live(&mut s.cpu));InvalidateRect(s.list,null(),0);}
unsafe fn detail(s:&State){if let Some(i)=current(s){let t=&TWEAKS[i];let raw=&s.values[i];let status=if raw.starts_with('✓'){"Уже настроено"}else if raw.starts_with('—'){"Недоступно (права или поддержка)"}else{"Не соответствует этой настройке"};set(s.detail,&format!("{}\n{}\n\n{}\n\nСтатус: {}.\nЗаписанное значение: {}\n{}\n{}",t.name,t.group,t.desc,status,raw.trim_start_matches(['✓','○','—']).trim(),if t.admin(){"Нужны права администратора."}else{"Текущий профиль пользователя."},if s.chosen.contains(&i){"ДОБАВЛЕНО В ПЛАН."}else{"Не добавлено в план."}));}}
unsafe fn preview(s:&State)->Result<String,String>{let ids=selected(s);catalog::validate(&ids)?;if ids.is_empty(){return Err("Выберите параметры.".into())}let mut t=String::new();for i in ids{let x=&TWEAKS[i];t+=&format!("• {} — {}\n",x.name,if s.values[i].starts_with('✓'){"уже настроено"}else if s.values[i].starts_with('—'){"нужна проверка прав/поддержки"}else{"изменить"});}Ok(t)}
unsafe fn worker(s:&mut State,job:impl FnOnce()->Result<String,String>+Send+'static){if s.busy{return}let(tx,rx)=mpsc::channel();s.rx=Some(rx);s.busy=true;for &b in &s.buttons{EnableWindow(b,0);}EnableWindow(s.list,0);set(s.log,"Выполняется…\r\nОкно можно оставить открытым.");set(s.stat,"Выполняется операция. Изменения не будут перезагружать компьютер.");thread::spawn(move||{let _=tx.send(std::panic::catch_unwind(std::panic::AssertUnwindSafe(job)).unwrap_or_else(|_|Err("Внутренняя ошибка".into())));});}
unsafe fn launch(s:&State,url:&str){let result=ShellExecuteW(s.h,w("open").as_ptr(),w(url).as_ptr(),null(),null(),SW_SHOWNORMAL);if result as isize<=32{message(s.h,"Не удалось открыть",url,MB_OK|MB_ICONWARNING);}}
unsafe fn popup(s:&State,id:i32,items:&[(i32,&str)])->i32{let menu=CreatePopupMenu();if menu.is_null(){return 0}for (i,text) in items{AppendMenuW(menu,MF_STRING,*i as usize,w(text).as_ptr());}let mut r:RECT=std::mem::zeroed();let c=GetDlgItem(s.h,id);GetWindowRect(c,&mut r);let id=TrackPopupMenu(menu,TPM_RETURNCMD|TPM_RIGHTBUTTON,r.left,r.bottom,0,s.h,null());DestroyMenu(menu);id as i32}
unsafe fn action(s:&mut State,id:i32){if s.busy{return}match id{
 SAFE=>{let i=popup(s,SAFE,&[(PRESET_SAFE,"Рекомендуемые: приватность, P2P, игровой режим"),(PRESET_GAMES,"Игровой: Game Mode + без фоновой записи"),(PRESET_DESKTOP,"Десктоп: OLED 5 мин, без автосна от сети"),(PRESET_BATTERY,"Ноутбук: экономия, сон и дисплей от батареи")]);if i!=0{action(s,i)}},
 HOME..=PAGE_ADV=>set_page(s,id),
 ADD_PLAN=>{if let Some(i)=current(s){s.chosen.insert(i);}update(s);detail(s);},
 DEL_PLAN=>{if let Some(i)=current(s){s.chosen.remove(&i);}update(s);detail(s);},
 PRESET_SAFE|PRESET_GAMES|PRESET_DESKTOP|PRESET_BATTERY=>{s.chosen.clear();for(i,t)in TWEAKS.iter().enumerate(){let pick=match id{PRESET_SAFE=>t.recommended,PRESET_GAMES=>["game_mode","capture","app_capture"].contains(&t.id),PRESET_DESKTOP=>["display5","sleep_never","hib_timeout"].contains(&t.id),_=>["dc_display5","dc_sleep15","dc_hib60"].contains(&t.id)};if pick{s.chosen.insert(i);}}set_page(s,match id{PRESET_SAFE=>HOME,PRESET_GAMES=>PAGE_GAME,_=>PAGE_PWR});set(s.log,"Набор добавлен в план. Система пока не изменена. Проверьте план и уберите лишние пункты.");},
 CLEAR=>{s.chosen.clear();update(s);detail(s);},
 REFRESH=>{s.values=TWEAKS.iter().map(engine::status).collect();update(s);detail(s);set(s.log,"Статусы обновлены. ✓ означает, что записанное значение совпадает с выбранным. Это не гарантия фактической поддержки драйвером или политикой.");},
 SHOWPREVIEW=>match preview(s){Ok(p)=>{set(s.log,&p);message(s.h,"План изменений (ничего не применено)",&p,MB_OK|MB_ICONINFORMATION);},Err(e)=>{message(s.h,"План",&e,MB_OK|MB_ICONWARNING);}},
 APPLY=>{let ids=selected(s);match preview(s){Err(e)=>{message(s.h,"Проверьте выбор",&e,MB_OK|MB_ICONWARNING);},Ok(p)=>{
 if ids.iter().any(|i|TWEAKS[*i].admin())&&!s.admin_ok{message(s.h,"Нужен администратор","Ничего не изменено. Нажмите «Права администратора…», заново выберите набор и проверьте план.",MB_OK|MB_ICONWARNING);return}
 let risky=ids.iter().filter_map(|i|{let t=&TWEAKS[*i];if t.group.contains("опыт")||matches!(t.kind,catalog::Kind::Hibernate(_))||t.id.starts_with("hags_")||["capture","app_capture","sleep_never","hib_timeout","pcie","usb","wifi","disk_idle","performance","fastboot_on","fastboot"].contains(&t.id){Some(format!("⚠ {}\n{}\n",t.name,t.desc))}else{None}}).collect::<Vec<_>>().join("\n");
 let text=format!("{p}\n{risky}\nПеред каждой записью сохраняется исходное значение.\nПрименить выбранные параметры? Защита и Windows Update не отключаются.");
 if ids.iter().any(|i|matches!(TWEAKS[*i].kind,catalog::Kind::Bcd{..})){
 if message(s.h,"ВНИМАНИЕ: загрузочные параметры BCD","Изменение таймеров загрузчика экспериментально, может повлиять на стабильность и загрузку Windows. Убедитесь, что есть резервная копия и среда восстановления. При включённом или неизвестном BitLocker программа откажется выполнять изменение.\n\nПродолжить к подтверждению?",MB_YESNO|MB_ICONWARNING|MB_DEFBUTTON2)!=IDYES{return}
 }
 if message(s.h,"Подтверждение изменений",&text,MB_YESNO|MB_ICONWARNING|MB_DEFBUTTON2)==IDYES{worker(s,move||engine::apply(&ids));}
 }}},
 UNDO=>{if message(s.h,"Откат последнего пакета","Восстановить исходные значения последнего пакета? Изменения, сделанные другими программами после него, могут быть пропущены.",MB_YESNO|MB_ICONQUESTION|MB_DEFBUTTON2)==IDYES{worker(s,engine::undo);}},
 ADMIN=>{if let Ok(p)=std::env::current_exe(){let path:Vec<u16>=p.as_os_str().encode_wide().chain(Some(0)).collect();let v=ShellExecuteW(s.h,w("runas").as_ptr(),path.as_ptr(),null(),null(),SW_SHOWNORMAL);if v as isize>32{PostMessageW(s.h,WM_CLOSE,0,0);}else{set(s.log,"Повышение прав не выполнено. Программа остаётся в режиме чтения.");}}},
 SCAN=>worker(s,engine::audit),
 LATENCY=>{let i=popup(s,LATENCY,&[(LOCAL_LAT,"Локальная задержка и активность дисков"),(INTERNET_LAT,"Ping 1.1.1.1 (5 пакетов)")]);if i!=0{action(s,i)}} ,
 LOCAL_LAT=>worker(s,engine::latency),
 INTERNET_LAT=>{if message(s.h,"Проверка интернета","Отправить 5 ICMP-запросов на публичный адрес 1.1.1.1 через текущий маршрут? VPN и DNS не меняются.",MB_YESNO|MB_ICONQUESTION|MB_DEFBUTTON2)==IDYES{worker(s,engine::internet_ping);}},
 INTEGRITY=>{if !s.admin_ok{message(s.h,"Требуется администратор","Запустите утилиту с повышенными правами. Проверки только читают, не выполняют ремонт.",MB_OK|MB_ICONWARNING);}else if message(s.h,"Диагностика Windows","Проверить DISM /ScanHealth, SFC /verifyonly и CHKDSK C: /scan? Может занять несколько минут. Ремонт не запускается.",MB_YESNO|MB_ICONQUESTION|MB_DEFBUTTON2)==IDYES{worker(s,engine::integrity);}},
 WINRUST=>launch(s,"https://github.com/HuhDept/WinRust"),
 COMPACT=>launch(s,"https://github.com/IridiumIO/CompactGUI"),
 UNIGET=>launch(s,"https://github.com/Devolutions/UniGetUI"),
 STORAGE=>{let i=popup(s,STORAGE,&[(CACHE_SCAN,"Посчитать старые кэши (без удаления)"),(CACHE_CLEAN,"Очистить старые кэши / .tmp"),(STORAGE_SETTINGS,"Хранилище и очистка Windows"),(CLEANMGR,"Классическая очистка диска Windows"),(DRIVE_OPTIMIZE,"Оптимизация дисков / TRIM Windows")]);if i!=0{action(s,i)}},
 CACHE_SCAN=>worker(s,||engine::cleanup(false)),
 CACHE_CLEAN=>{if s.admin_ok{message(s.h,"Очистка в обычном режиме","Для безопасности очистка пользовательского кэша доступна без повышенных прав. Закройте утилиту и откройте её обычным двойным кликом.",MB_OK|MB_ICONINFORMATION);return}if message(s.h,"Очистка кэшей: без отката","Удалить только файлы старше 7 суток в пользовательских D3DSCache, NVIDIA DXCache/GLCache/NV_Cache и .tmp внутри LocalAppData\\Temp? Запущенные игры и установщики лучше закрыть. Шейдеры будут пересозданы, первое время возможны рывки. Операция НЕ восстанавливается. Системные файлы и папки не удаляются.",MB_YESNO|MB_ICONWARNING|MB_DEFBUTTON2)==IDYES{worker(s,||engine::cleanup(true));}},
 STORAGE_SETTINGS=>launch(s,"ms-settings:storagesense"),
 CLEANMGR=>launch(s,&format!(r"{}\System32\cleanmgr.exe",std::env::var("SystemRoot").unwrap_or_else(|_|r"C:\Windows".into()))),
 DRIVE_OPTIMIZE=>launch(s,&format!(r"{}\System32\dfrgui.exe",std::env::var("SystemRoot").unwrap_or_else(|_|r"C:\Windows".into()))),
 PRIVACY=>launch(s,"ms-settings:privacy"),
 UPDATE=>launch(s,"ms-settings:windowsupdate"),
 POWER=>{let i=popup(s,POWER,&[(PWR_REPORT,"Схемы, запросы и причины пробуждения"),(PWR_ENERGY,"Аудит энергоэффективности (60 секунд)"),(PWR_SETTINGS,"Параметры сна и питания Windows"),(POWER_CLASSIC,"Все схемы и произвольные тайм-ауты (Windows)")]);if i!=0{action(s,i)}},
 PWR_REPORT=>worker(s,engine::power_report),
 PWR_ENERGY=>{if !s.admin_ok{message(s.h,"Требуется администратор","Откройте с правами администратора. Аудит длится 60 секунд, желательно оставить ПК в простое.",MB_OK|MB_ICONINFORMATION);}else if message(s.h,"Аудит энергии","Запустить 60-секундную диагностику powercfg /energy? Отчёт сохраняется локально; настройки не меняются.",MB_YESNO|MB_ICONQUESTION|MB_DEFBUTTON2)==IDYES{worker(s,engine::energy_report);}},
 PWR_SETTINGS=>launch(s,"ms-settings:powersleep"),
 POWER_CLASSIC=>launch(s,&format!(r"{}\System32\powercfg.cpl",std::env::var("SystemRoot").unwrap_or_else(|_|r"C:\Windows".into()))),
 REPORT=>{let t=txt(s.log);match engine::save_report(&t){Ok(p)=>launch(s,&p.to_string_lossy()),Err(e)=>{message(s.h,"Отчёт",&e,MB_OK|MB_ICONWARNING);}}},
 NETWORK=>launch(s,"ms-settings:network-status"),
 PORTFOLIO=>launch(s,"https://github.com/ProstoDaniil/Vulkanizer-Pro"),
 BACKUP=>{match engine::backup_dir(){Ok(p) if p.is_dir()=>launch(s,&p.to_string_lossy()),_=>{message(s.h,"Журналы отката","Пока нет записанных пакетов.",MB_OK|MB_ICONINFORMATION);}}},
 _=>{}
}}
unsafe fn draw(s:&State,d:&DRAWITEMSTRUCT)->LRESULT{
 let dc=d.hDC;let mut r=d.rcItem;let sel=d.itemState&ODS_SELECTED!=0;let disabled=d.itemState&ODS_DISABLED!=0;let focus=d.itemState&ODS_FOCUS!=0;
 SetBkMode(dc,TRANSPARENT as i32);let font=SelectObject(dc,s.fonts[0]);
 if d.CtlType==ODT_BUTTON{
 let is_accent=matches!(d.CtlID as i32,APPLY|ADD_PLAN)||d.CtlID as i32==s.page;
 let bg=if disabled{rgb(27,34,44)}else if is_accent{if sel{rgb(54,159,153)}else{rgb(57,207,190)}}else if sel{rgb(52,70,90)}else{rgb(32,45,63)};
 let b=CreateSolidBrush(rgb(16,21,30));FillRect(dc,&r,b);DeleteObject(b);
 let br=CreateSolidBrush(bg);let pn=CreatePen(PS_SOLID,1,if focus{rgb(90,222,215)}else{rgb(55,75,93)});let ob=SelectObject(dc,br);let op=SelectObject(dc,pn);
 RoundRect(dc,r.left+1,r.top+1,r.right-1,r.bottom-1,10,10);SelectObject(dc,ob);SelectObject(dc,op);DeleteObject(br);DeleteObject(pn);
 SetTextColor(dc,if disabled{rgb(110,125,139)}else if is_accent{rgb(5,35,39)}else{rgb(232,242,248)});
 DrawTextW(dc,w(&txt(d.hwndItem)).as_ptr(),-1,&mut r,DT_CENTER|DT_VCENTER|DT_SINGLELINE|DT_NOPREFIX);
 }else if d.CtlType==ODT_LISTBOX{
 let row=d.itemID as usize;
 if let Some(&i)=s.visible.get(row){let t=&TWEAKS[i];
 let bg=if sel{rgb(32,54,72)}else if row%2==0{rgb(24,33,45)}else{rgb(28,38,51)};
 let b=CreateSolidBrush(bg);FillRect(dc,&r,b);DeleteObject(b);
 if sel{let mut line=r;line.right=line.left+sc(3,s.dpi);let b=CreateSolidBrush(rgb(57,207,190));FillRect(dc,&line,b);DeleteObject(b);}
 let mut name=r;name.left+=sc(14,s.dpi);name.right-=sc(156,s.dpi);SetTextColor(dc,rgb(220,232,242));
 let title=format!("{}{}",if t.group.contains("опыт"){"⚠ "}else{""},t.name);
 DrawTextW(dc,w(&title).as_ptr(),-1,&mut name,DT_SINGLELINE|DT_VCENTER|DT_END_ELLIPSIS|DT_NOPREFIX);
 let mut v=r;v.left=v.right-sc(150,s.dpi);v.right-=sc(11,s.dpi);
 let (badge,col)=if s.chosen.contains(&i){("В ПЛАНЕ",rgb(92,242,219))}else if s.values[i].starts_with('✓'){("НАСТРОЕНО",rgb(92,225,171))}else if s.values[i].starts_with('—'){("НЕДОСТУПНО",rgb(131,146,164))}else{("НЕ НАСТРОЕНО",rgb(176,193,210))};
 SetTextColor(dc,col);DrawTextW(dc,w(badge).as_ptr(),-1,&mut v,DT_RIGHT|DT_SINGLELINE|DT_VCENTER|DT_NOPREFIX);if focus{DrawFocusRect(dc,&r);}
 }
 }else{SelectObject(dc,font);return 0}
 SelectObject(dc,font);1
}
unsafe extern "system" fn wnd(h:HWND,m:u32,wp:WPARAM,lp:LPARAM)->LRESULT{
 let p=GetWindowLongPtrW(h,GWLP_USERDATA) as *mut State;
 if m==WM_CREATE{let s=build(h,GetDpiForSystem());SetWindowLongPtrW(h,GWLP_USERDATA,Box::into_raw(s) as isize);SetTimer(h,1,300,None);return 0}
 if !p.is_null(){let s=&mut *p;match m{
 WM_COMMAND=>{let id=(wp&0xffff) as i32;if id==SEARCH{if ((wp>>16)&0xffff) as u32==EN_CHANGE as u32{let q=txt(lp as HWND).to_lowercase();if !q.trim().is_empty(){if let Some(i)=s.visible.iter().position(|&i|{let t=&TWEAKS[i];format!("{} {} {}",t.group,t.name,t.id).to_lowercase().contains(q.trim())}){SendMessageW(s.list,LB_SETCURSEL,i,0);SendMessageW(s.list,LB_SETTOPINDEX,i,0);detail(s);update(s);}}}return 0}if id==LIST{if ((wp>>16)&0xffff) as u32==LBN_SELCHANGE{detail(s);update(s);}}else{action(s,id)}return 0},
 WM_DRAWITEM=>return draw(s,&*(lp as *const DRAWITEMSTRUCT)),
 WM_CTLCOLORSTATIC|WM_CTLCOLORDLG|WM_CTLCOLOREDIT|WM_CTLCOLORLISTBOX=>{let dc=wp as HDC;let c=lp as HWND;let input=c==s.log||c==s.detail||c==s.list;SetTextColor(dc,rgb(223,235,245));SetBkColor(dc,if input{rgb(24,33,45)}else{rgb(16,21,30)});return (if input{s.field}else{s.back}) as isize},
 WM_ERASEBKGND=>{let mut r:RECT=std::mem::zeroed();GetClientRect(h,&mut r);FillRect(wp as HDC,&r,s.back);return 1},
 WM_TIMER=>{let m=s.rx.as_ref().and_then(|r|match r.try_recv(){Ok(r)=>Some(r),Err(mpsc::TryRecvError::Disconnected)=>Some(Err("Выполнение прервано".into())),Err(_)=>None});
 if let Some(r)=m{s.rx=None;s.busy=false;for &b in &s.buttons{EnableWindow(b,1);}EnableWindow(s.list,1);s.values=TWEAKS.iter().map(engine::status).collect();let msg=r.unwrap_or_else(|e|format!("Ошибка: {e}"));if (msg.starts_with("Изменено:")&&!msg.contains('✗'))||msg.starts_with("Все выбранные параметры"){s.chosen.clear();}set(s.log,&msg);update(s);detail(s);}
 else{set(s.live,&engine::live(&mut s.cpu));}return 0},
 WM_CLOSE=>{if s.busy{message(h,"Операция выполняется","Дождитесь окончания и сохранения журнала.",MB_OK|MB_ICONINFORMATION);return 0}DestroyWindow(h);return 0},
 WM_NCDESTROY=>{KillTimer(h,1);SetWindowLongPtrW(h,GWLP_USERDATA,0);let s=Box::from_raw(p);for f in s.fonts{DeleteObject(f);}DeleteObject(s.back);DeleteObject(s.field);PostQuitMessage(0);return DefWindowProcW(h,m,wp,lp)},
 _=>{}
 }}
 DefWindowProcW(h,m,wp,lp)
}
pub fn run(){unsafe{
 let mut controls=INITCOMMONCONTROLSEX{dwSize:std::mem::size_of::<INITCOMMONCONTROLSEX>() as u32,dwICC:ICC_STANDARD_CLASSES};InitCommonControlsEx(&mut controls);
 let d=GetDpiForSystem();let ins=GetModuleHandleW(null());let cls=w("HopeWindowsToolkit01");let title=w("Hope Windows Toolkit 0.1.0");
 let mut wc:WNDCLASSW=std::mem::zeroed();wc.lpfnWndProc=Some(wnd);wc.hInstance=ins;wc.lpszClassName=cls.as_ptr();wc.hCursor=LoadCursorW(null_mut(),IDC_ARROW);wc.hIcon=LoadIconW(ins,1usize as *const u16);if wc.hIcon.is_null(){wc.hIcon=LoadIconW(null_mut(),IDI_APPLICATION);}RegisterClassW(&wc);
 let style=WS_OVERLAPPED|WS_CAPTION|WS_SYSMENU|WS_MINIMIZEBOX;let mut r=RECT{left:0,top:0,right:sc(1058,d),bottom:sc(755,d)};AdjustWindowRectEx(&mut r,style,0,0);let h=CreateWindowExW(0,cls.as_ptr(),title.as_ptr(),style,CW_USEDEFAULT,CW_USEDEFAULT,r.right-r.left,r.bottom-r.top,null_mut(),null_mut(),ins,null());if h.is_null(){return}ShowWindow(h,SW_SHOW);UpdateWindow(h);
 let mut m:MSG=std::mem::zeroed();while GetMessageW(&mut m,null_mut(),0,0)>0{if IsDialogMessageW(h,&m)==0{TranslateMessage(&m);DispatchMessageW(&m);}}
}}


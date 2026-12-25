#![cfg_attr(not(test),windows_subsystem = "windows")]
mod catalog;
mod engine;
mod gui;
use std::path::PathBuf;
fn main(){
 let args:Vec<_>=std::env::args_os().collect();
 if args.get(1).is_some_and(|x|x=="--report") {
   if let Some(p)=args.get(2){let mode=args.get(3).and_then(|s|s.to_str()).unwrap_or("audit");
   let body=match mode{"latency"=>engine::latency(),"power"=>engine::power_report(),"cleanup"=>engine::cleanup(false),"status"=>Ok(engine::read_only_cli()),_=>engine::audit()};
   let report=format!("Hope Windows Toolkit 0.1.0 / {mode}\n{}\n{}",if mode=="audit"{engine::read_only_cli()}else{String::new()},body.unwrap_or_else(|e|format!("Ошибка: {e}")));let _=std::fs::write(PathBuf::from(p),report); }
   return
 }
 gui::run();
}


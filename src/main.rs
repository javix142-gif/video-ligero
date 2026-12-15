#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
mod app;
#[cfg(all(target_os = "linux", not(feature = "win-check")))]
mod gtk_ui;
#[cfg(any(windows, feature = "win-check"))]
mod win_ui;
use std::{ffi::OsString, path::PathBuf};
use video_ligero::*;
fn cli(args: &[OsString]) -> Result<()> {
    let tools = Tools::discover()?;
    let cancel = new_cancel();
    let op = args.first().and_then(|s| s.to_str()).unwrap_or("");
    match op {
        "probe" if args.len()==2=>{let p=PathBuf::from(&args[1]);let i=probe(&tools,&p,&cancel)?;println!("{} | {}x{} | {:.3}s | audio: {}",i.bytes,i.width,i.height,i.duration,i.audio);Ok(())},
        "compress"|"split" if args.len()==4=>{let p=PathBuf::from(&args[1]);let out=PathBuf::from(&args[2]);let n=args[3].to_str().and_then(|x|x.parse::<u32>().ok()).ok_or("Valor inválido")?;let operation=if op=="compress"{Operation::Compress(n)}else{Operation::Split(n)};let r=execute(&tools,&p,&out,operation,&cancel,|p|eprintln!("{:>3.0}% {}",p.fraction*100.,p.phase))?;println!("{}",r.summary());Ok(())},
        _=>Err("Uso: video-ligero [probe VIDEO | compress VIDEO CARPETA 30|52|75 | split VIDEO CARPETA 2|3|4|5]".into())
    }
}
fn main() {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let smoke = args.first().is_some_and(|s| s == "--smoke-test");
    let gui = args.is_empty() || smoke || args.first().is_some_and(|s| s == "--gui");
    let prefill = if args.first().is_some_and(|s| s == "--gui") {
        args.get(1).map(PathBuf::from)
    } else {
        None
    };
    if gui {
        #[cfg(all(target_os = "linux", not(feature = "win-check")))]
        let r = gtk_ui::run(prefill, smoke);
        #[cfg(any(windows, feature = "win-check"))]
        let r = win_ui::run(prefill, smoke);
        #[cfg(not(any(windows, target_os = "linux", feature = "win-check")))]
        let r: Result<()> = Err("Interfaz no disponible en esta plataforma".into());
        if let Err(e) = r {
            eprintln!("{e}");
            std::process::exit(1)
        }
    } else if let Err(e) = cli(&args) {
        eprintln!("{e}");
        std::process::exit(1)
    }
}

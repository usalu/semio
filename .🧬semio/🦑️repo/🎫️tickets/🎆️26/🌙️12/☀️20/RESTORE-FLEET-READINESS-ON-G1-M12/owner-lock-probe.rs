//! 🔒️ Scratch-only process-lock probe; it does not touch the live replica.
use std::{env,fs::{self,OpenOptions},io::{self,BufRead,BufReader,Write},path::Path,process::{Child,Command,Stdio}};

fn owner(path:&Path,hold:bool)->io::Result<()> {
 let file=OpenOptions::new().read(true).write(true).create(true).open(path)?;
 match file.try_lock() {
  Ok(())=>{
   println!("locked");io::stdout().flush()?;
   if hold {let mut s=String::new();io::stdin().read_line(&mut s)?;}
  },
  Err(error)=>{println!("busy:{error:?}");io::stdout().flush()?;}
 }
 Ok(())
}
fn spawn(path:&Path)->io::Result<(Child,String)> {
 let mut child=Command::new(env::current_exe()?).arg("hold").arg(path).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn()?;
 let mut line=String::new();BufReader::new(child.stdout.take().unwrap()).read_line(&mut line)?;
 Ok((child,line.trim().into()))
}
fn release(mut child:Child)->io::Result<()> {
 child.stdin.take().unwrap().write_all(b"release\n")?;
 assert!(child.wait()?.success());Ok(())
}
fn main()->io::Result<()> {
 let args:Vec<_>=env::args_os().collect();
 let path=Path::new(args.get(2).expect("scratch lock path"));
 if args[1]=="hold" {return owner(path,true)}
 let (a,status)=spawn(path)?;assert_eq!(status,"locked");
 let (mut b,status)=spawn(path)?;assert!(status.starts_with("busy:"),"second owner must block: {status}");assert!(b.wait()?.success());
 #[cfg(unix)] {
  fs::remove_file(path)?;
  let (c,status)=spawn(path)?;assert_eq!(status,"locked","unlink creates a second lock identity");
  release(c)?;println!("replacement split identity reproduced");
 }
 release(a)?;
 let (d,status)=spawn(path)?;assert_eq!(status,"locked");release(d)?;
 println!("exclusive owner, release, and reacquisition verified");Ok(())
}

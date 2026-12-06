//! 🐧 Private Linux init probing the real ledger actor under kernel contention.
use std::{fs,io::{self,BufRead,BufReader,Write},path::Path,process::{Child,ChildStdin,ChildStdout,Command,Stdio},time::Duration};
use serde_json::{json,Value};
unsafe extern "C" { fn kill(pid:i32,sig:i32)->i32; fn syscall(number:i64,...)->i64; fn sync(); }
struct Actor { child:Child, input:ChildStdin, output:BufReader<ChildStdout> }
impl Actor {
 fn new(root:&str)->Self{let mut child=Command::new("/actor").arg(root).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();let input=child.stdin.take().unwrap();let output=BufReader::new(child.stdout.take().unwrap());let mut actor=Self{child,input,output};assert_eq!(actor.read()["ready"],true);actor}
 fn read(&mut self)->Value{let mut line=String::new();assert!(self.output.read_line(&mut line).unwrap()>0);serde_json::from_str(&line).unwrap()}
 fn call(&mut self,op:&str,value:Option<&str>)->String{writeln!(self.input,"{}",json!({"op":op,"value":value})).unwrap();self.input.flush().unwrap();self.read()["result"].as_str().unwrap().to_owned()}
}
impl Drop for Actor {fn drop(&mut self){let _=self.child.kill();let _=self.child.wait();}}
fn run(){
 let vectors:Value=serde_json::from_str(include_str!("capacity-lock-conformance.json")).unwrap();let marker=vectors["marker"].as_str().unwrap();
 let root="/tmp/ledger-proof";fs::create_dir_all("/tmp").unwrap();let _=fs::remove_dir_all(root);
 assert!(Command::new("/actor").args(["--init",root]).status().unwrap().success());assert!(Command::new("/actor").args(["--init",root]).status().unwrap().success());
 let mut a=Actor::new(root);let mut b=Actor::new(root);
 assert_eq!(a.call("acquire",None),"acquired");assert_eq!(b.call("acquire",None),"busy");assert_eq!(a.call("release",None),"released");assert_eq!(b.call("acquire",None),"acquired");
 assert_eq!(b.call("write",Some(marker)),"written");assert_eq!(a.call("release",None),"not-held");assert_eq!(a.call("acquire",None),"busy");assert_eq!(b.call("holds",None),"held");let record:Value=serde_json::from_slice(&fs::read(Path::new(root).join("grants/test_grant.json")).unwrap()).unwrap();assert_eq!(record["label"],marker);assert_eq!(record["id"],"test_grant");assert_eq!(b.call("release",None),"released");
 assert_eq!(a.call("acquire",None),"acquired");assert_eq!(unsafe{kill(a.child.id() as i32,19)},0);std::thread::sleep(Duration::from_millis(100));assert_eq!(b.call("acquire",None),"busy");a.child.kill().unwrap();a.child.wait().unwrap();assert_eq!(b.call("acquire",None),"acquired");assert_eq!(b.call("release",None),"released");
 for _ in 0..8{assert_eq!(b.call("acquire",None),"acquired");assert_eq!(b.call("release",None),"released");}
 let unknown="/tmp/ledger-unknown";let _=fs::remove_dir_all(unknown);fs::create_dir(unknown).unwrap();fs::write(format!("{unknown}/foreign"),b"unchanged").unwrap();assert!(!Command::new("/actor").args(["--init",unknown]).status().unwrap().success());let refused=Command::new("/actor").arg(unknown).stdin(Stdio::piped()).output().unwrap();let reply:Value=serde_json::from_slice(&refused.stdout).unwrap();assert_eq!(reply["ready"],false);assert_eq!(fs::read(format!("{unknown}/foreign")).unwrap(),b"unchanged");assert_eq!(fs::read_dir(unknown).unwrap().count(),1);
 println!("SEMIO_CAPACITY_LEDGER_LINUX_PASS cases=5 actor_pid={} marker={}",b.child.id(),marker);let _=io::stdout().flush();drop(a);drop(b);fs::remove_dir_all(root).unwrap();fs::remove_dir_all(unknown).unwrap();
}
fn main(){let result=std::panic::catch_unwind(run);if result.is_err(){eprintln!("SEMIO_CAPACITY_LEDGER_LINUX_FAIL");}let _=io::stderr().flush();unsafe{sync();syscall(142,0xfee1deadu32,672274793u32,0x4321fedcu32,0usize);}std::thread::sleep(Duration::from_secs(2));std::process::exit(if result.is_ok(){0}else{1});}

use serde_json::{json,Value};
mod owner {
 use serde_json::{json,Value};
 pub fn number(v:&Value)->u64{v.as_u64().unwrap_or(1)}
 pub fn policy()->Value{json!({})} pub fn store_protocol()->Value{json!({})}
 pub fn text(v:&Value)->&str{v.as_str().unwrap_or("unused")}
 pub mod tick { #[derive(Debug,PartialEq)] pub enum Owner{Unknown,Gone,Queued,Alive} }
 pub mod warden_pause { #[derive(Clone,Copy)] pub struct Pause; pub fn elapsed(a:u64,b:u64,_:u64,_:Option<Pause>)->u64{b.saturating_sub(a)} }
 pub mod writer { pub mod physical { pub struct PhysicalLock; impl PhysicalLock { pub fn try_take(&self)->std::io::Result<bool>{Ok(false)} } }
 #[path="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/🔒️writer/🚦️queue/🦀️.rs"] pub mod queue; }
}
use owner::writer::queue::{own_start,ticket_owner};
use owner::tick::Owner;
use std::{process::Command,collections::HashSet};
fn ps(pid:u32)->Option<String>{let o=Command::new("ps").env("LC_ALL","C.UTF-8").args(["-o","lstart=","-p",&pid.to_string()]).output().map_err(|e|println!("PS_SPAWN_ERROR {e}")).ok()?; if !o.status.success(){println!("PS_ERROR {}",String::from_utf8_lossy(&o.stderr));return None} Some(String::from_utf8_lossy(&o.stdout).trim().to_string())}
fn main(){for x in ["/bin/ps","/usr/bin/ps","/lib/ld-musl-aarch64.so.1","/usr/lib/libproc2.so.0"] {println!("FILE {x} {:?} {:?}",std::fs::symlink_metadata(x).map(|m|m.len()),std::fs::read_link(x));}std::env::set_var("PATH","/bin:/usr/bin");let _=Command::new("mount").args(["-t","proc","proc","/proc"]).status(); let _=std::fs::create_dir_all("/dev");let _=Command::new("mount").args(["-t","devtmpfs","devtmpfs","/dev"]).status();let mut child=Command::new("sleep").arg("30").spawn().unwrap();let own=std::process::id();let other=child.id();let a=ps(own);let b=ps(other);println!("BIRTH own={:?} queue={:?} other={:?}",a,own_start(),b);if let (Some(a),Some(b))=(a,b){assert_eq!(own_start(),Some(a.as_str()));assert_eq!(ticket_owner(&HashSet::new(),&json!({"pid":own,"start":a})),Owner::Alive);assert_eq!(ticket_owner(&HashSet::new(),&json!({"pid":other,"start":b})),Owner::Alive);assert_eq!(ticket_owner(&HashSet::new(),&json!({"pid":other,"start":"wrong"})),Owner::Gone);println!("LINUX_BIRTH_PASS")} else {println!("LINUX_BIRTH_UNAVAILABLE")};let _=child.kill();let _=child.wait();let _=Command::new("poweroff").arg("-f").status();}

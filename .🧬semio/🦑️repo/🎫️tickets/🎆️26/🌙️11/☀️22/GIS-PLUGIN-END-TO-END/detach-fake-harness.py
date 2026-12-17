from pathlib import Path
import subprocess
import sys
root, compiler=map(Path,sys.argv[1:])
ticket=root / ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GIS-PLUGIN-END-TO-END"
source=root / "🧰️framework/🔨️modules/🏃️process/💿️image-detach/🦀️.rs"
generated=ticket / "🗑️generated/detach-fake.rs"
output=ticket / "🗑️generated/detach-fake-test"
stub=r'''extern crate self as semio_framework_io_ordered_json;
pub enum Json { Arr(Vec<Json>), Null }
impl Json {pub fn parse(_:&str)->Option<Self>{None} pub fn get(&self,_:&str)->Option<&Self>{None} pub fn as_str(&self)->Option<&str>{None}}
'''
main=r'''
use std::cell::{Cell,RefCell};use std::time::Duration;use detach::*;
struct Fake{present:Cell<bool>,owners:usize,actions:RefCell<Vec<&'static str>>}
impl Ports for Fake{
 fn inventory(&self,_:&dyn Fn()->bool)->Result<Vec<Image>,String>{Ok(if self.present.get(){vec![Image{image:"/image".into(),entities:vec![Entity{mount:"/mount".into(),device:"/dev/disk1s1".into()}]}]}else{vec![]})}
 fn holders_empty(&self,_:&str,_:&dyn Fn()->bool)->Result<bool,String>{self.actions.borrow_mut().push("census");Ok(self.owners==0)}
 fn detach(&self,_:&str,force:bool,_:&dyn Fn()->bool)->Result<(),String>{self.actions.borrow_mut().push(if force{"force"}else{"detach"});self.present.set(false);Ok(())}
 fn wait(&self,_:Duration,_:&dyn Fn()->bool)->Result<(),String>{Ok(())}
}
fn main(){
 for (image,force,present,owners,want,actions) in [("/image",Force::Never,true,0,true,vec!["detach"]),("/image",Force::Direct,true,0,true,vec!["census","force"]),("/image",Force::Direct,true,1,false,vec!["census"]),("/different",Force::Never,true,0,false,vec![]),("/image",Force::Never,false,0,true,vec![])]{
 let fake=Fake{present:Cell::new(present),owners,actions:RefCell::new(vec![])};let request=Request{image,mount:Some("/mount"),device:None,device_attached_by_caller:false,root:None,force};
 assert_eq!(detach(&fake,&request,None,&str::to_owned,&||false).detached,want);assert_eq!(*fake.actions.borrow(),actions);}
 let protected=protected_owner(&[("/image","/mount")],&str::to_owned).unwrap();
 for (image,force) in [("/wrong",Force::Never),("/image",Force::Direct)]{let fake=Fake{present:Cell::new(true),owners:0,actions:RefCell::new(vec![])};let request=Request{image,mount:Some("/mount"),device:None,device_attached_by_caller:false,root:None,force};assert!(!detach(&fake,&request,Some(&protected),&str::to_owned,&||false).detached);assert!(fake.actions.borrow().is_empty());}
 println!("5 fake-port detach cases and 2 protected-owner refusals passed");
}
'''
generated.parent.mkdir(parents=True,exist_ok=True)
generated.write_text(stub+'#[path='+repr(str(source)).replace("'",'"')+'] mod detach;\n'+main)
try:
 subprocess.run([str(compiler),"--edition","2021","--crate-name","detach_fake",str(generated),"-o",str(output)],cwd=root,check=True)
 subprocess.run([str(output)],cwd=root,check=True)
finally:
 generated.unlink(missing_ok=True);output.unlink(missing_ok=True)

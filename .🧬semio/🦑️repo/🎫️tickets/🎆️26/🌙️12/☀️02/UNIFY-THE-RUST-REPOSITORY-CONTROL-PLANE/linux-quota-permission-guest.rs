use semio_framework_filesystem_workspace::{Workspace,AllocationBounds};
use std::{fs,os::unix::{fs::PermissionsExt,process::CommandExt},process::Command};
unsafe extern "C" { fn setgid(gid:u32)->i32; fn setuid(uid:u32)->i32; }
fn main(){
 if std::env::args().nth(1).as_deref()==Some("child"){
  let w=Workspace::new(std::path::Path::new("/tmp/quota-permission")).unwrap();let b=AllocationBounds{maximum_entries:100,maximum_depth:8,maximum_bytes:1024*1024,maximum_links:100};let e=w.observe_allocation(b,&||false,&mut |_|{}).expect_err("unreadable directory must not return a partial success");println!("QUOTA_PERMISSION_PASS kind={:?}",e.kind);return;
 }
 fs::set_permissions("/",fs::Permissions::from_mode(0o755)).unwrap();fs::create_dir_all("/tmp/quota-permission/unreadable").unwrap();fs::set_permissions("/tmp",fs::Permissions::from_mode(0o777)).unwrap();fs::set_permissions("/tmp/quota-permission",fs::Permissions::from_mode(0o755)).unwrap();fs::set_permissions("/tmp/quota-permission/unreadable",fs::Permissions::from_mode(0o000)).unwrap();
 let mut c=Command::new("/probe");c.arg("child");unsafe{c.pre_exec(||{if setgid(65534)!=0||setuid(65534)!=0{return Err(std::io::Error::last_os_error())}Ok(())});}let r=c.status().unwrap();println!("UNPRIVILEGED_CHILD_EXIT {:?}",r.code());let _=Command::new("/bin/busybox").args(["poweroff","-f"]).status();assert!(r.success());
}

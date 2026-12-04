use semio_framework_filesystem_workspace::Workspace;
use std::{env,fs,path::Path};
fn main() {
    let args:Vec<_>=env::args().skip(1).collect();
    let root=Path::new(&args[0]);
    let path=root.join("publication");
    let case=args[1].as_str();
    if case=="directory" { fs::create_dir(&path).unwrap(); } else { fs::write(&path,b"publication").unwrap(); }
    if case=="linked" { fs::hard_link(&path,root.join("alias")).unwrap(); }
    let store=Workspace::new(root).unwrap();
    let predecessor=store.entry_facts("publication",&||false).unwrap().unwrap();
    if case=="replaced" { fs::rename(&path,root.join("previous")).unwrap(); fs::write(&path,b"publication").unwrap(); }
    let removed=store.retire_owned_file("publication",&predecessor).is_ok();
    assert_eq!(removed,!path.exists());
    println!("{removed}");
}

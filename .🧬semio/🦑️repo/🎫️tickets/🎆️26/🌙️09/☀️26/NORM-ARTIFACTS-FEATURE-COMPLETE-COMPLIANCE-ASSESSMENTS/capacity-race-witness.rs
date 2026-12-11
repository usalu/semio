use semio_framework_filesystem_workspace::{ErrorKind, Workspace};
use std::cell::Cell;
use std::fs;
use std::path::PathBuf;

fn main() {
    let args: Vec<_> = std::env::args().collect();
    let root = PathBuf::from(&args[1]);
    let path = root.join("source");
    let staged = root.join("staged");
    fs::write(&path, &args[2]).unwrap();
    fs::write(&staged, &args[3]).unwrap();
    let workspace = Workspace::new(&root).unwrap();
    let calls = Cell::new(0);
    let mut offered = false;
    let result = workspace.observe_owned_file_bytes("source", 1024, None, &|| {
        let call = calls.get() + 1;
        calls.set(call);
        if call == 2 { fs::rename(&staged, &path).unwrap(); }
        false
    }, &mut |_| offered = true);
    assert_eq!(format!("{:?}", result.unwrap_err().kind), args[4]);
    assert_eq!(offered, args[5] == "true");
    let mut current = Vec::new();
    workspace.observe_owned_file_bytes("source", 1024, None, &|| false, &mut |chunk| current.extend_from_slice(chunk)).unwrap().unwrap();
    assert_eq!(current, args[3].as_bytes());
    fs::hard_link(&path, root.join("alias")).unwrap();
    let result = workspace.observe_owned_file_bytes("source", 1024, None, &|| false, &mut |_| panic!("unexpected bytes from hard link"));
    assert_eq!(result.unwrap_err().kind, ErrorKind::Boundary);
    println!("Workspace replacement, retry and hard-link rejection passed.");
}

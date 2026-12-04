use super::*;
use std::cell::Cell;
use std::path::PathBuf;

#[test]
fn the_shared_inventory_has_one_budget_and_never_admits_links() {
    let fixture=parse(include_str!("🔣️.json"));
    let base=std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map_or_else(std::env::temp_dir,PathBuf::from);
    let box_=base.join(format!("limits-inventory-{}",std::process::id()));
    let root=box_.join("root");
    let outside=box_.join("outside");
    fs::create_dir_all(&outside).unwrap();
    fs::write(outside.join("ghost.py"),"").unwrap();
    for path in names(&fixture["files"]){
        let file=root.join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file,"").unwrap();
    }
    #[cfg(unix)] {
        std::os::unix::fs::symlink(&outside,root.join("src/linked")).unwrap();
        std::os::unix::fs::symlink(outside.join("ghost.py"),root.join("src/link.py")).unwrap();
    }
    let root=root.canonicalize().unwrap();
    let mut paths:Vec<_>=names(&fixture["paths"]).collect();
    let maximum=fixture["maximumFiles"].as_u64().unwrap() as usize;
    for _ in 0..2 {
        let got=collect(&root,&paths,maximum,&||false).unwrap();
        assert_eq!(json!({"files":got.files,"manifests":got.manifests,"truncated":got.truncated}),fixture["expected"]);
        paths.reverse();
    }
    let checks=Cell::new(0);
    let aborted=collect(&root,&paths,maximum,&||{checks.set(checks.get()+1); checks.get()==7}).err().unwrap();
    assert_eq!(aborted.kind(),io::ErrorKind::Interrupted);
    fs::remove_dir_all(box_).unwrap();
}

#[test]
fn interrupted_io_is_not_cancellation_without_a_cancel_signal() {
    assert_eq!(failure_status(&io::Error::from(io::ErrorKind::Interrupted), &|| false, 75),75);
    assert_eq!(failure_status(&io::Error::from(io::ErrorKind::Interrupted), &|| true, 75),130);
    assert_eq!(failure_status(&io::Error::from(io::ErrorKind::TimedOut), &|| false, 75),75);
}

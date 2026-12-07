//! 📁 Measure one verified nested workspace listing repeatedly.
use semio_framework_filesystem_workspace::Workspace;
use std::{env,path::Path,sync::atomic::AtomicBool,time::Instant};
fn main() {
    let args: Vec<_>=env::args().collect();
    let workspace=Workspace::new(Path::new(&args[1])).unwrap();
    let cancelled=AtomicBool::new(false);
    let start=Instant::now();
    for _ in 0..8 {
        let entries=workspace.list(&args[2],&cancelled,&mut |_| {}).unwrap();
        assert_eq!(entries.len(),256);
        assert!(entries.iter().all(|entry| !entry.directory));
    }
    println!("{}",start.elapsed().as_micros());
}

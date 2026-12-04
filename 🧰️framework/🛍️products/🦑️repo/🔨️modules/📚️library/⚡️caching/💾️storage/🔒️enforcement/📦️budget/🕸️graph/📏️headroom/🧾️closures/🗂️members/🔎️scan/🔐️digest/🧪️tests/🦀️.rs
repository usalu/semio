//! 🧪 Exercises cancellation and concurrent pathname replacement through real physical files.

use super::*;
use std::{cell::Cell,fs,path::PathBuf,time::{SystemTime,UNIX_EPOCH}};

struct Scratch(PathBuf);
impl Scratch {
    fn new() -> Self {
        let parent=std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map_or_else(std::env::temp_dir,PathBuf::from);
        let suffix=SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let root=parent.join(format!("gv-{}-{suffix}",std::process::id()));
        fs::create_dir(&root).unwrap();
        Self(root)
    }
}
impl Drop for Scratch {
    fn drop(&mut self) { let _=fs::remove_dir_all(&self.0); }
}

#[test]
fn interrupted_stream_has_no_digest_frame() {
    let root=Scratch::new();
    let name=format!("build-input-closures/{}.json","a".repeat(64));
    let file=root.0.join(&name);
    fs::create_dir(file.parent().unwrap()).unwrap();
    fs::write(file,vec![42;131072]).unwrap();
    let (device,index)=Workspace::new(&root.0).unwrap().root_identity().unwrap();
    let request=format!("{}\n{}\n",json!({"version":1,"root":root.0,"identity":{"device":device.to_string(),"index":index.to_string()}}),json!({"path":name,"stamp":null}));
    let polls=Cell::new(0);
    let cancel=|| { polls.set(polls.get()+1);polls.get()>=4 };
    let mut output=Vec::new();
    let err=run(request.as_bytes(),&mut output,&cancel).unwrap_err();
    assert_eq!(err.kind(),io::ErrorKind::Interrupted);
    assert_eq!(output,b"{\"version\":1}\n");
}

#[cfg(unix)]
#[test]
fn changing_the_leaf_name_does_not_authorize_a_digest() {
    let root=Scratch::new();
    let name="record";
    let leaf=root.0.join(name);
    let substitute=root.0.join("replacement");
    fs::write(&leaf,vec![42;32768]).unwrap();
    fs::write(&substitute,vec![42;32768]).unwrap();
    let workspace=Workspace::new(&root.0).unwrap();
    let renamed=Cell::new(false);
    let result=workspace.observe_indexed_bytes(name,32768,None,&||false,&mut |_| {
        if !renamed.replace(true) { fs::rename(&substitute,&leaf).unwrap(); }
    }).unwrap();
    assert_eq!(result,IndexedRead::Stale);
}

#[test]
fn substituted_image_is_refused_before_any_output() {
    let root=Scratch::new();
    let (device,index)=Workspace::new(&root.0).unwrap().root_identity().unwrap();
    let request=format!("{}\n",json!({"version":1,"root":root.0,"identity":{"device":device.to_string(),"index":index.wrapping_add(1).to_string()}}));
    let mut output=Vec::new();
    assert!(run(request.as_bytes(),&mut output,&||false).is_err());
    assert!(output.is_empty());
}

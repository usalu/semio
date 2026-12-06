//! 🧪️ Checks declared quota arithmetic and actual Linux directory allocation custody.

use super::*;
use semio_framework_filesystem_workspace::AllocationBounds;
use std::{cell::Cell,os::unix::fs::{MetadataExt,symlink},path::PathBuf,time::{Duration,Instant}};

#[test]
fn directory_quota_arithmetic() {
    let source=include_str!("../../../../🌡️host-capacity/💽️disk/🧪️tests/directory-quota.json");
    let values:Value=serde_json::from_str(source).unwrap();
    assert_eq!(values["blockBytes"],protocol()["usage"]["blockBytes"]);
    for case in values["allocationCases"].as_array().unwrap(){
        let (capacity,allocated)=directory_blocks(case["filesystemBytes"].as_u64().unwrap(),case["allocatedBytes"].as_u64().unwrap()).unwrap();
        assert_eq!(json!(capacity),case["capacityBytes"],"{case}");
        assert_eq!(json!(capacity-allocated),case["availableBytes"],"{case}");
    }
}

struct Scratch(PathBuf);
impl Drop for Scratch{fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}

#[test]
fn directory_quota_linux_live() {
    let parent=std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let directory=Scratch(parent.join(format!("live-quota-{}",std::process::id())));
    let root=&directory.0;
    let mount=root.join(mount_name());
    let volume=root.join(protocol()["volume"].as_str().unwrap());
    let anchor=root.join(protocol()["anchor"].as_str().unwrap());
    fs::create_dir_all(mount.join("nested")).unwrap();
    fs::create_dir(&volume).unwrap();
    let backing=volume.metadata().unwrap();
    let filesystem=33554432_u64;
    let maximum=34603008_u64;
    let wire=format!("{{\"version\":1,\"kind\":\"directory-partition\",\"filesystemBytes\":{filesystem},\"maximumPhysicalBytes\":{maximum},\"underlying\":{{\"dev\":\"{}\",\"ino\":\"{}\",\"mode\":{}}}}}\n",backing.dev(),backing.ino(),backing.mode());
    fs::write(&anchor,&wire).unwrap();
    let data=mount.join("nested/data");
    fs::write(&data,vec![42;65536]).unwrap();
    fs::hard_link(&data,mount.join("hard")).unwrap();
    let sparse=mount.join("sparse");
    fs::File::create(&sparse).unwrap().set_len(262144).unwrap();
    symlink("nested/data",mount.join("symlink")).unwrap();
    let original=[mount.clone(),mount.join("nested"),data.clone(),sparse.clone(),mount.join("symlink")];
    let expected=original.iter().map(|path|path.symlink_metadata().unwrap().blocks()*512).sum::<u64>();
    let until=||Instant::now()+Duration::from_secs(2);
    let mut progress=0;
    let active=live_directory_space(root,until(),&||false,&mut |entries|progress=entries).unwrap();
    let (capacity,allocated)=directory_blocks(filesystem,expected).unwrap();
    assert!(active.attached);
    assert_eq!(active.capacity_bytes,capacity);
    assert_eq!(active.free_bytes,capacity-allocated);
    assert_eq!(progress,6);
    let workspace=Workspace::new(&mount).unwrap();
    let limits=AllocationBounds{maximum_entries:2,maximum_depth:8,maximum_bytes:maximum,maximum_links:5};
    assert_eq!(workspace.observe_allocation(limits,&||false,&mut |_|{}).unwrap_err().kind,semio_framework_filesystem_workspace::ErrorKind::TooManyEntries);
    let cancelled=Cell::new(false);
    assert!(matches!(live_directory_space(root,until(),&||cancelled.get(),&mut |entries|{if entries==3{cancelled.set(true);}}),Err(ProbeError::Cancelled)));
    let injected=Cell::new(false);
    let pending=root.join(protocol()["swap"]["temporary"].as_str().unwrap());
    let changing=live_directory_space(root,until(),&||false,&mut |entries|{
        if entries>1&&!injected.replace(true){fs::create_dir(&pending).unwrap();}
    });
    assert!(changing.is_err());
    fs::remove_dir(&pending).unwrap();
    fs::remove_file(&anchor).unwrap();
    symlink(&data,&anchor).unwrap();
    assert!(live_directory_space(root,until(),&||false,&mut |_|{}).is_err());
    fs::remove_file(&anchor).unwrap();
    fs::write(&anchor,wire).unwrap();
    fs::rename(&mount,&pending).unwrap();
    fs::rename(&volume,&mount).unwrap();
    fs::rename(&pending,&volume).unwrap();
    let inactive=live_directory_space(root,until(),&||false,&mut |_|{}).unwrap();
    assert!(!inactive.attached);
    assert_eq!(inactive.free_bytes,active.free_bytes);
    println!("DIRECTORY_QUOTA_LIVE {}",json!({"capacityBytes":capacity,"allocatedBytes":expected,"freeBytes":active.free_bytes,
        "entries":progress,"cancelled":true,"changed":true,"symlinkRefused":true,"inactive":true}));
}

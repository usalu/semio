//! 💽️ Observes mounted and directory-backed cache partitions without acquiring leases.

use super::{check, read_text, Measured, ProbeError};
use semio_framework_filesystem_workspace::Workspace;
use semio_framework_repo_preflight::physical::{platform, volume};
use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde_json::{json, Value};
use std::{collections::{BTreeMap,BTreeSet}, fs, path::{Path,PathBuf}, sync::LazyLock, thread};

pub(super) const DIRECTORY_SOURCE:&str=include_str!("../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🧬️schema/🔣️.json");
static DIRECTORY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(DIRECTORY_SOURCE).expect("authored directory storage schema"));
static BACKENDS: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(include_str!("../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔌️backends/🧬️schema/🔣️.json")).expect("authored native storage backends"));
static ANCHOR: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| OwnedJsonSchemaValidator::compile(&json!({"definitions":DIRECTORY["definitions"],"$ref":"#/definitions/Anchor"}).to_string()).expect("authored directory anchor schema"));

#[path = "⚓️anchor/🦀️.rs"]
mod anchor;

#[derive(Clone, Copy)]
pub(super) struct Partition {
    pub name: &'static str,
    pub measure: Measured,
    pub capacity_bytes: Option<u64>,
    pub envelope_bytes: Option<u64>,
    pub host_allocated_bytes: Option<u64>,
    pub reclaimable_bytes: Option<u64>,
}

fn protocol() -> &'static Value { &DIRECTORY["definitions"]["Protocol"]["const"] }
pub(super) fn mount_name() -> &'static str { protocol()["root"].as_str().expect("authored volume root") }

fn backing(directory: &Path) -> &'static Value {
    let policy = &BACKENDS["definitions"]["Protocol"]["const"];
    let declared = policy["backends"].as_array().expect("authored storage backends");
    let uses = |row: &Value, capability: &Value| row["capabilities"].as_array().is_some_and(|items|items.contains(capability));
    let score = |row:&Value| policy["preferred"].as_array().expect("storage capabilities").iter().filter(|capability| uses(row,capability)).count();
    declared.iter().find(|row| directory.join(row["backingFilename"].as_str().unwrap()).exists()).or_else(|| {
        declared.iter().rev().filter(|row| row["platforms"].as_array().is_some_and(|items|items.iter().any(|name|name==platform()))).max_by_key(|row|score(row))
    }).expect("native storage backend for supported host")
}

fn has_capability(row: &Value, name: &str) -> bool { row["capabilities"].as_array().is_some_and(|items|items.iter().any(|item|item==name)) }

pub(super) fn partitions(images: BTreeSet<PathBuf>, now: u64, cancelled: &(dyn Fn() -> bool + Sync)) -> Result<BTreeMap<PathBuf,Partition>,ProbeError> {
    thread::scope(|scope| {
        let reads: Vec<_> = images.into_iter().map(|directory| {
            let image = directory.clone();
            (directory,scope.spawn(move || observe(&image,now,cancelled)))
        }).collect();
        reads.into_iter().map(|(directory,read)| Ok((directory,read.join().map_err(|_|ProbeError::Unavailable)??))).collect()
    })
}

fn volume_receipt(directory: &Path) -> Option<u64> {
    let value: Value = serde_json::from_str(&read_text(&directory.join(protocol()["receipt"].as_str()?), 128 * 1024).ok()?).ok()?;
    value["maximumPhysicalBytes"].as_u64().filter(|bytes|*bytes<=9_007_199_254_740_991)
}

fn observe(directory: &Path, now: u64, cancelled: &dyn Fn() -> bool) -> Result<Partition,ProbeError> {
    check(cancelled)?;
    let empty = |name| Partition { name, measure:Measured::UNKNOWN, capacity_bytes:None,envelope_bytes:volume_receipt(directory),host_allocated_bytes:None,reclaimable_bytes:None };
    let Ok(parent) = directory.symlink_metadata() else { return Ok(empty("absent")); };
    let mount = directory.join(mount_name());
    let inside = mount.symlink_metadata().ok();
    let backend = backing(directory);
    let image = directory.join(backend["backingFilename"].as_str().unwrap());
    if has_capability(backend,"mounted-volume") && mounted(&parent,inside.as_ref()) {
        let physical = volume(&mount).map_err(|_| ProbeError::Unavailable)?;
        let bytes = mounted_use(&mount,physical.total_bytes,physical.free_bytes,cancelled);
        check(cancelled)?;
        let blocks = shard_blocks(directory,cancelled).or_else(||fixed_blocks(directory).zip(bytes).map(|(allocated,used)|(allocated,allocated.saturating_sub(used))));
        return Ok(Partition { name:"mounted", measure:Measured{used_bytes:bytes,partial:bytes.is_none(),source:if bytes.is_some(){"statfs"}else{"unknown"},recorded_at_ms:None},capacity_bytes:Some(physical.total_bytes),envelope_bytes:volume_receipt(directory),host_allocated_bytes:blocks.map(|row|row.0),reclaimable_bytes:blocks.map(|row|row.1) });
    }
    let anchor = directory.join(protocol()["anchor"].as_str().unwrap());
    if anchor.symlink_metadata().is_ok() {
        if let Some((capacity,used)) = directory_use(directory,&anchor,now,cancelled)? {
            check(cancelled)?;
            return Ok(Partition { name:"mounted",measure:Measured{used_bytes:Some(used),partial:false,source:"statfs",recorded_at_ms:None},capacity_bytes:Some(capacity),envelope_bytes:volume_receipt(directory),host_allocated_bytes:None,reclaimable_bytes:None });
        }
        return Ok(empty("detached"));
    }
    Ok(empty(if image.symlink_metadata().is_ok(){"detached"}else if inside.is_some(){"directory"}else{"absent"}))
}

struct DirectoryGuard {
    workspace:Workspace,
    anchor:anchor::Proof,
    mount:anchor::Identity,
    volume:anchor::Identity,
    attached:bool,
}

fn pending(directory:&Path)->bool{
    let swap=&protocol()["swap"];
    ["intent","temporary"].into_iter().any(|key|!matches!(directory.join(swap[key].as_str().unwrap()).symlink_metadata(),
        Err(error) if error.kind()==std::io::ErrorKind::NotFound))
}

impl DirectoryGuard {
    fn open(directory:&Path,anchor_path:&Path,cancelled:&dyn Fn()->bool)->Result<Self,ProbeError>{
        if pending(directory){return Err(ProbeError::Unavailable);}
        let workspace=Workspace::new(directory).map_err(|_|ProbeError::Unavailable)?;
        let anchor=anchor::read(&workspace,anchor_path,protocol()["maximumAnchorBytes"].as_u64().unwrap(),cancelled)?;
        let mount=anchor::identity(&directory.join(mount_name())).ok_or(ProbeError::Unavailable)?;
        let volume=anchor::identity(&directory.join(protocol()["volume"].as_str().unwrap())).ok_or(ProbeError::Unavailable)?;
        if !mount.same_device(&volume)||mount.same_inode(&volume){return Err(ProbeError::Unavailable);}
        let attached=volume==anchor.anchor.underlying;
        if !attached&&mount!=anchor.anchor.underlying{return Err(ProbeError::Unavailable);}
        let guard=Self{workspace,anchor,mount,volume,attached};
        guard.current(directory,anchor_path,cancelled)?;
        Ok(guard)
    }

    #[cfg(any(target_os="linux",target_os="macos",windows))]
    fn content(&self,cancelled:&dyn Fn()->bool)->Result<Workspace,ProbeError>{
        let choice=if self.attached{mount_name()}else{protocol()["volume"].as_str().unwrap()};
        self.workspace.anchored_directory(choice,cancelled).map_err(|_|ProbeError::Unavailable)
    }

    fn current(&self,directory:&Path,anchor_path:&Path,cancelled:&dyn Fn()->bool)->Result<(),ProbeError>{
        if pending(directory)
            || anchor::read(&self.workspace,anchor_path,protocol()["maximumAnchorBytes"].as_u64().unwrap(),cancelled)?!=self.anchor
            || anchor::identity(&directory.join(mount_name())).as_ref()!=Some(&self.mount)
            || anchor::identity(&directory.join(protocol()["volume"].as_str().unwrap())).as_ref()!=Some(&self.volume){
            return Err(ProbeError::Unavailable);
        }
        Ok(())
    }
}

fn directory_use(directory: &Path, anchor_path: &Path, now: u64, cancelled:&dyn Fn()->bool) -> Result<Option<(u64,u64)>,ProbeError> {
    let guard=DirectoryGuard::open(directory,anchor_path,cancelled)?;
    if !guard.attached{return Ok(None);}
    let usage = &protocol()["usage"];
    let receipt = directory.join(usage["recordDirectory"].as_str().unwrap()).join(usage["recordFile"].as_str().unwrap());
    let unavailable=|_|ProbeError::Unavailable;
    let value: Value = serde_json::from_str(&read_text(&receipt,4096).map_err(unavailable)?).map_err(|_|ProbeError::Unavailable)?;
    let used = value["bytes"].as_u64().ok_or(ProbeError::Unavailable)?;
    let measured = value["atMs"].as_u64().ok_or(ProbeError::Unavailable)?;
    if now.saturating_sub(measured)>usage["statusMaximumAgeMilliseconds"].as_u64().unwrap(){return Err(ProbeError::Unavailable);}
    guard.current(directory,anchor_path,cancelled)?;
    Ok(Some(directory_blocks(guard.anchor.anchor.filesystem_bytes,used)?))
}

fn directory_blocks(filesystem:u64,used:u64)->Result<(u64,u64),ProbeError>{
    let block=protocol()["usage"]["blockBytes"].as_u64().unwrap();
    let capacity=filesystem/block;
    if capacity==0{return Err(ProbeError::Unavailable);}
    Ok((capacity*block,capacity.min(used.div_ceil(block))*block))
}

#[cfg(any(target_os="linux",target_os="macos",windows))]
pub(super) fn supports_directory_partition(directory:&Path)->bool{
    let anchor_path=directory.join(protocol()["anchor"].as_str().unwrap());
    DirectoryGuard::open(directory,&anchor_path,&||false)
        .is_ok_and(|guard|guard.attached && guard.content(&||false).is_ok_and(|content|content.allocation_available()))
}

#[cfg(any(target_os="linux",target_os="macos",windows))]
pub(super) fn live_directory_space(directory:&Path,until:std::time::Instant,cancelled:&dyn Fn()->bool,
    progress:&mut dyn FnMut(u64))->Result<super::DirectoryPartitionSpace,ProbeError>{
    use semio_framework_filesystem_workspace::AllocationBounds;
    let anchor_path=directory.join(protocol()["anchor"].as_str().unwrap());
    let guard=DirectoryGuard::open(directory,&anchor_path,cancelled)?;
    let usage=&protocol()["usage"];
    let selected=guard.content(cancelled)?;
    let maximum=guard.anchor.anchor.maximum_physical_bytes;
    let block=usage["blockBytes"].as_u64().unwrap();
    let limit=protocol()["maximumEntries"].as_u64().unwrap().max(maximum.div_ceil(block).saturating_mul(usage["entryFactor"].as_u64().unwrap()));
    let bounds=AllocationBounds{maximum_entries:limit,maximum_depth:protocol()["maximumDepth"].as_u64().unwrap() as usize,
        maximum_bytes:usage["metadata"]["maximumExactInteger"].as_u64().unwrap(),
        maximum_links:protocol()["maximumEntries"].as_u64().unwrap() as usize};
    let check=||cancelled()||std::time::Instant::now()>=until;
    let used=selected.observe_allocation(bounds,&check,progress);
    super::check(cancelled)?;
    let used=used.map_err(|_|ProbeError::Unavailable)?;
    guard.current(directory,&anchor_path,&check)?;
    let (capacity,allocated)=directory_blocks(guard.anchor.anchor.filesystem_bytes,used.bytes)?;
    Ok(super::DirectoryPartitionSpace {attached:guard.attached,declared_bytes:guard.anchor.anchor.filesystem_bytes,
        capacity_bytes:capacity,free_bytes:capacity-allocated})
}

#[cfg(unix)]
fn mounted(parent: &fs::Metadata, child: Option<&fs::Metadata>) -> bool {
    use std::os::unix::fs::MetadataExt;
    child.is_some_and(|child|child.is_dir() && child.dev()!=parent.dev())
}
#[cfg(not(unix))]
fn mounted(_: &fs::Metadata, _: Option<&fs::Metadata>) -> bool { false }

#[cfg(unix)]
fn blocks(path: &Path) -> Option<u64> {
    use std::os::unix::fs::MetadataExt;
    path.metadata().ok()?.blocks().checked_mul(512)
}
#[cfg(not(unix))]
fn blocks(_: &Path) -> Option<u64> { None }

#[cfg(all(test,unix))]
#[path = "🧪️tests/quota.rs"]
mod quota_tests;

#[cfg(all(test, unix))]
#[test]
fn directory_partition_anchor_requires_the_original_single_canonical_file_and_mode() {
    use std::{io::Write,os::unix::fs::MetadataExt};
    let input:Value=serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/directory-anchor.json")).unwrap();
    let parent=std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    for case in input["cases"].as_array().unwrap() {
        let id=case["id"].as_str().unwrap();
        let root=super::tests::Scratch(parent.canonicalize().unwrap().join(format!("cache-anchor-{}-{id}-{}",std::process::id(),super::now_ms())));
        let rules=protocol();
        let volume=root.0.join(rules["volume"].as_str().unwrap());
        fs::create_dir_all(&volume).unwrap();
        fs::create_dir(root.0.join(mount_name())).unwrap();
        let facts=volume.metadata().unwrap();
        let mode=if case["mutation"]=="mode"{facts.mode()^0o200}else{facts.mode()};
        let mut wire=format!("{{\"version\":1,\"kind\":\"directory-partition\",\"filesystemBytes\":{},\"maximumPhysicalBytes\":{},\"underlying\":{{\"dev\":\"{}\",\"ino\":\"{}\",\"mode\":{mode}}}}}\n",
            input["filesystemBytes"],input["maximumPhysicalBytes"],facts.dev(),facts.ino());
        if case["mutation"]=="noncanonical-whitespace" { wire.insert(1,' '); }
        let anchor=root.0.join(rules["anchor"].as_str().unwrap());
        fs::File::create(&anchor).unwrap().write_all(wire.as_bytes()).unwrap();
        if case["mutation"]=="hard-link" {fs::hard_link(&anchor,root.0.join("extra")).unwrap();}
        let usage=&rules["usage"];
        let receipt=root.0.join(usage["recordDirectory"].as_str().unwrap());
        fs::create_dir(&receipt).unwrap();
        fs::write(receipt.join(usage["recordFile"].as_str().unwrap()),json!({"bytes":input["usageBytes"],"atMs":100}).to_string()).unwrap();
        let result=directory_use(&root.0,&anchor,100,&||false);
        assert_eq!(result.is_ok(),case["acceptable"],"{id}");
        if let Ok(Some((size,usage)))=result {
            assert_eq!(size,input["filesystemBytes"]);
            let block=rules["usage"]["blockBytes"].as_u64().unwrap();
            assert_eq!(usage,input["usageBytes"].as_u64().unwrap().div_ceil(block)*block);
        }
    }
}

#[cfg(all(test,target_os="macos"))]
#[test]
fn an_image_attached_below_its_partition_directory_is_observed_as_mounted_and_a_detached_one_is_not() {
    use std::process::{Command,Stdio};
    struct Attached(PathBuf);
    impl Drop for Attached { fn drop(&mut self) { let _ = Command::new("hdiutil").args(["detach","-force"]).arg(&self.0).stdout(Stdio::null()).stderr(Stdio::null()).status(); } }
    let parent=std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let root=parent.canonicalize().unwrap().join(format!("observe-image-{}-{}",std::process::id(),super::now_ms()));
    fs::create_dir_all(root.join(mount_name())).unwrap();
    let backing=backing(&root)["backingFilename"].as_str().unwrap().to_owned();
    let image=root.join(&backing);
    let made=Command::new("hdiutil").args(["create","-size","32m","-fs","APFS","-volname","observe","-quiet"]).arg(image.with_extension("")).status().unwrap();
    assert!(made.success());
    let created=fs::read_dir(&root).unwrap().flatten().map(|row|row.path()).find(|path|path.extension().is_some_and(|name|name=="dmg")).unwrap();
    if created!=image { fs::rename(&created,&image).unwrap(); }
    let detached=observe(&root,0,&||false).unwrap();
    assert_eq!(detached.name,"detached");
    assert!(detached.measure.used_bytes.is_none());
    let attach=Command::new("hdiutil").args(["attach","-nobrowse","-quiet","-mountpoint"]).arg(root.join(mount_name())).arg(&image).status().unwrap();
    assert!(attach.success());
    let _guard=Attached(root.join(mount_name()));
    let mounted=observe(&root,0,&||false).unwrap();
    assert_eq!(mounted.name,"mounted");
    assert!(mounted.capacity_bytes.is_some_and(|bytes|bytes>0));
    assert!(mounted.measure.used_bytes.is_some_and(|bytes|bytes>0&&bytes<=mounted.capacity_bytes.unwrap()));
}

pub(super) fn fixed_blocks(directory: &Path) -> Option<u64> { blocks(&directory.join("fixed.dmg")) }

#[cfg(target_os="macos")]
#[path = "🍎️macos/🦀️.rs"]
mod macos;
#[cfg(target_os="macos")]
use macos::{mounted_use,shard_blocks};

#[cfg(not(target_os="macos"))]
fn mounted_use(_: &Path, total: u64, free: u64, _: &dyn Fn() -> bool) -> Option<u64> { total.checked_sub(free) }
#[cfg(not(target_os="macos"))]
fn shard_blocks(_: &Path, _: &dyn Fn() -> bool) -> Option<(u64,u64)> { None }

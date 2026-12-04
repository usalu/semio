//! 🍎️ Reads mounted APFS used bytes and sparse backing allocations on macOS.

use super::{blocks, read_text, volume, OwnedJsonSchemaValidator};
use serde_json::{json,Value};
use std::{collections::BTreeMap,io::Read,path::Path,process::{Command,Stdio},sync::LazyLock,thread,time::{Duration,Instant}};

static DISK_INFO: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(include_str!("../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/⚖️availability/🧬️schema/🔣️.json")).expect("authored disk info schema")["definitions"]["DiskInfo"]["const"].clone());
static SHARD: LazyLock<Value> = LazyLock::new(||serde_json::from_str(include_str!("../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🧬️schema/🔣️.json")).expect("authored image shard schema"));
static EVENT: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| OwnedJsonSchemaValidator::compile(&json!({"definitions":SHARD["definitions"],"$ref":"#/definitions/Event"}).to_string()).expect("authored image shard event schema"));

fn string(key:&str)->&'static str { DISK_INFO[key].as_str().expect("authored diskutil field") }

fn read_diskutil(mount: &Path, cancelled: &dyn Fn() -> bool) -> Option<String> {
    let mut child = Command::new(string("infoProgram"))
        .args(DISK_INFO["infoArguments"].as_array()?.iter().map(|value|value.as_str().unwrap()))
        .arg(mount).env_clear().env("PATH","/usr/bin:/bin:/usr/sbin:/sbin").env("LANG","C").env("LC_ALL","C")
        .stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
    let stdout=child.stdout.take()?;
    let output=thread::spawn(move || {
        let mut data=String::new();
        stdout.take(128 * 1024 + 1).read_to_string(&mut data).ok()?;
        (data.len()<=128*1024).then_some(data)
    });
    let deadline=Instant::now()+Duration::from_secs(3);
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return output.join().ok().flatten().filter(|_|status.success()),
            Ok(None) if !cancelled() && Instant::now()<deadline => thread::sleep(Duration::from_millis(5)),
            _ => { let _=child.kill(); let _=child.wait(); let _=output.join(); return None; }
        }
    }
}

fn field<'a>(plist: &'a str, key: &str, tag: &str) -> Option<&'a str> {
    let key_tag=format!("<key>{key}</key>");
    let (_,value)=plist.split_once(&key_tag)?;
    if value.contains(&key_tag) { return None; }
    let value=value.trim_start().strip_prefix(&format!("<{tag}>"))?;
    Some(value.split_once(&format!("</{tag}>"))?.0)
}

fn xml_string(value: &str) -> Option<String> {
    let mut decoded=String::with_capacity(value.len());
    let mut rest=value;
    while let Some((before,after))=rest.split_once('&') {
        decoded.push_str(before);
        let (named,tail)=after.split_once(';')?;
        decoded.push(match named { "amp"=>'&',"lt"=>'<',"gt"=>'>',"quot"=>'"',"apos"=>'\'', decimal if decimal.starts_with("#x")=>char::from_u32(u32::from_str_radix(&decimal[2..],16).ok()?)?, decimal if decimal.starts_with('#')=>char::from_u32(decimal[1..].parse().ok()?)?, _=>return None });
        rest=tail;
    }
    decoded.push_str(rest);
    Some(decoded)
}

fn volume_used(plist: &str, mount: &Path, capacity: u64) -> Option<u64> {
    if field(plist,string("filesystemTypeKey"),"string")?!=string("darwinFilesystemType") { return None; }
    let target=xml_string(field(plist,string("mountPointKey"),"string")?)?;
    if Path::new(&target)!=mount && mount.canonicalize().ok().as_deref()!=Some(Path::new(&target)) { return None; }
    let used=field(plist,string("volumeUsedKey"),"integer")?.parse().ok()?;
    (used>0 && used<=capacity).then_some(used)
}

pub(super) fn mounted_use(mount: &Path, total: u64, _: u64, cancelled: &dyn Fn() -> bool) -> Option<u64> {
    volume_used(&read_diskutil(mount,cancelled)?,mount,total)
}

fn layouts(log:&str, maximum:usize, cancelled:&dyn Fn()->bool) -> Option<BTreeMap<String,String>> {
    let mut live: BTreeMap<String,(String,String)> = BTreeMap::new();
    let (complete,_) = log.rsplit_once('\n')?;
    for (index,line) in complete.lines().filter(|line|!line.is_empty()).enumerate() {
        if index>=maximum || cancelled() { return None; }
        let row:Value=serde_json::from_str(line).ok()?;
        EVENT.validate_json(line).ok()?;
        let id=row["id"].as_str()?;
        match row["type"].as_str()? {
            "born" => {
                let key=row["key"].as_str()?;
                if live.get(id).is_some_and(|(current,_)|current!=key) { return None; }
                live.entry(id.to_owned()).or_insert((key.to_owned(),row["path"].as_str()?.to_owned()));
            }
            "grown"|"shrunk" if live.contains_key(id) => {}
            "retired" if live.remove(id).is_some() => {}
            _ => return None,
        }
    }
    Some(live.into_iter().map(|(id,(_,path))|(id,path)).collect())
}

pub(super) fn shard_blocks(directory:&Path,cancelled:&dyn Fn()->bool)->Option<(u64,u64)> {
    let policy=&SHARD["definitions"]["Protocol"]["const"];
    let max=policy["maximumLedgerEvents"].as_u64()? as usize;
    let max_line=policy["maximumLedgerLineBytes"].as_u64()? as usize;
    let log=read_text(&directory.join(policy["ledgerFile"].as_str()?),max.checked_mul(max_line)?).ok()?;
    let layouts=layouts(&log,max,cancelled)?;
    if layouts.is_empty() { return None; }
    let image=policy["imageName"].as_str()?;
    let home=directory.join(policy["mountDirectory"].as_str()?);
    let shards=directory.join(policy["directory"].as_str()?);
    let locations=std::iter::once((directory.join(image),home.clone())).chain(layouts.into_iter().map(|(id,path)|(shards.join(id).join(image),home.join(path))));
    let mut allocated=0_u64;
    let mut slack=0_u64;
    for (backing,mount) in locations {
        if cancelled() { return None; }
        let data=volume(&mount).ok()?;
        let bytes=blocks(&backing)?;
        allocated=allocated.checked_add(bytes)?;
        slack=slack.checked_add(bytes.saturating_sub(data.total_bytes.saturating_sub(data.available_bytes)))?;
    }
    Some((allocated,slack))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apfs_volume_matches_the_shared_cache_usage_fixture() {
        let usage: Value = serde_json::from_str(include_str!("../../../🧪️tests/📁️directory/usage.json")).expect("authored cache usage fixture");
        let plist = format!("<plist><dict><key>MountPoint</key><string>{}</string><key>FilesystemType</key><string>{}</string><key>CapacityInUse</key><integer>{}</integer></dict></plist>",
            usage["plist"]["MountPoint"].as_str().unwrap(), usage["plist"]["FilesystemType"].as_str().unwrap(), usage["plist"]["CapacityInUse"].as_u64().unwrap());
        let mount = Path::new(usage["mount"].as_str().unwrap());
        let capacity = usage["expected"]["capacityBytes"].as_u64().unwrap();
        assert_eq!(volume_used(&plist, mount, capacity), usage["expected"]["usedBytes"].as_u64());
        assert_eq!(volume_used(&plist, &mount.with_extension("foreign"), capacity), None);
    }

    #[test]
    fn apfs_volume_binds_the_mount_path_and_handles_xml_entities() {
        let plist="<plist><dict><key>MountPoint</key><string>/mount&amp; é</string><key>CapacityInUse</key><integer>2048</integer><key>FilesystemType</key><string>apfs</string></dict></plist>";
        assert_eq!(volume_used(plist,Path::new("/mount& é"),4096),Some(2048));
        assert_eq!(volume_used(plist,Path::new("/different"),4096),None);
        assert_eq!(volume_used(plist,Path::new("/mount& é"),1024),None);
    }
}

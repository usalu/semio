//! 🍎️ Reads mounted APFS used bytes and sparse backing allocations on macOS.

use super::{blocks, read_text, volume, OwnedJsonSchemaValidator};
use serde_json::{json,Value};
use std::{collections::BTreeMap,path::Path,sync::LazyLock};

static SHARD: LazyLock<Value> = LazyLock::new(||serde_json::from_str(include_str!("../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🧬️schema/🔣️.json")).expect("authored image shard schema"));
static EVENT: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| OwnedJsonSchemaValidator::compile(&json!({"definitions":SHARD["definitions"],"$ref":"#/definitions/Event"}).to_string()).expect("authored image shard event schema"));

pub(super) fn mounted_use(mount: &Path, capacity: u64, _: u64, cancelled: &dyn Fn() -> bool) -> Option<u64> {
    if cancelled() { return None; }
    semio_framework_repo_preflight::physical::apfs_volume_used_bytes(mount)
        .ok().flatten().filter(|used| *used > 0 && *used <= capacity && !cancelled())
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
    fn mounted_apfs_allocation_matches_the_independent_volume_fixture() {
        let fixture: Value = serde_json::from_str(include_str!("../../../🧪️tests/📁️directory/apfs-volume.json")).unwrap();
        assert_eq!(mounted_use(Path::new(env!("CARGO_MANIFEST_DIR")), u64::MAX, 0, &|| false), None);
        if let Some(path) = std::env::var_os("SEMIO_TEST_APFS_VOLUME") {
            let mount = Path::new(&path);
            let observed: u64 = std::env::var("SEMIO_TEST_APFS_USED").unwrap().parse().unwrap();
            for query in fixture["queries"].as_array().unwrap() {
                let capacity = if query["capacity"] == "volume" { fixture["maximumBytes"].as_u64().unwrap() } else { observed-1 };
                let expected = (query["result"] == "observed").then_some(observed);
                let path = mount.join(query["path"].as_str().unwrap());
                assert_eq!(mounted_use(&path, capacity, 0, &|| query["cancelled"].as_bool().unwrap()), expected);
            }
        }
    }
}

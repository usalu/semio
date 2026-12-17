//! 🧹️ Retires checked regular Products leaves under the Original's live borrowed platform writer.

use crate::borrowed_writer::BorrowedWriter;
use crate::GraphStoreLeaseKeys;
use semio_framework_repo_cache_store::{named_entry, read_charge_record};
use semio_framework_filesystem_workspace::{EntryFacts, Workspace};
use semio_framework_repo_cache_budget::RepositoryBudget;
use semio_framework_native_storage_backend_selection::{backends, environment, select, Selection};
use semio_framework_schema_validator::{JsonBufferBounds, OwnedJsonSchemaValidator, parse_bounded_buffer};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::{Duration, Instant, UNIX_EPOCH};

const SCHEMA: &str = include_str!("../../../../../../../🏗️build/🔧️tools/🐙️semio/🗄️store/🗑️reset/retirement.json");
const RESET_LAW: &str = include_str!("../../../../../../../🏗️build/🔧️tools/🐙️semio/🗄️store/🗑️reset/🔣️.json");
const ENGINE: &str = include_str!("../../../../../../../🏗️build/🔧️tools/🐙️semio/🧬️schema/🔣️.json");
const BACKEND_SOURCE: &str = "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔌️backends/🧬️schema/🔣️.json";
const BACKEND_SCHEMA: &str = include_str!("../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔌️backends/🧬️schema/🔣️.json");
static VALIDATOR: LazyLock<OwnedJsonSchemaValidator> =
    LazyLock::new(|| OwnedJsonSchemaValidator::compile(SCHEMA).expect("Semio Products retirement schema"));
struct Law { request_bytes: usize, milliseconds: u64, namespaces: Vec<String>, ledger: String }
static LAW: LazyLock<Law> = LazyLock::new(|| {
    let parse = |text: &str| parse_bounded_buffer(text, JsonBufferBounds::for_bytes(text.len()), &|| false).expect("Semio Products law");
    let retirement = parse(SCHEMA);
    let policy = &retirement["definitions"]["Policy"]["const"];
    let reset = parse(RESET_LAW);
    let namespaces = reset["definitions"]["Policy"]["const"]["namespaces"].as_array().expect("namespaces")
        .iter().map(|name|name.as_str().expect("namespace").to_owned()).collect();
    Law { request_bytes: policy["maximumRequestBytes"].as_u64().expect("request bytes") as usize,
        milliseconds: policy["maximumMilliseconds"].as_u64().expect("deadline"), namespaces,
        ledger: parse(ENGINE)["definitions"]["Policy"]["const"]["ledgerDirectory"].as_str().expect("ledger").to_owned() }
});

fn id(value: &str) -> Option<(u64, u64)> {
    let (device, index) = value.split_once(':')?;
    let result = (device.parse::<u64>().ok()?, index.parse::<u64>().ok()?);
    (value == format!("{}:{}", result.0, result.1)).then_some(result)
}
fn relative_image(workspace: &Path, id: &str) -> Option<PathBuf> {
    RepositoryBudget::partition_directories().find(|row| row.0 == id).map(|row| workspace.join(row.1))
}
fn backing_name(platform: &str, values: [Option<String>; 3]) -> Option<String> {
    let words = |value: &str| value.split(',').map(str::trim).filter(|word| !word.is_empty()).map(str::to_owned).collect();
    let [backend, require, prefer] = values;
    let selection = Selection { platform: Some(platform.to_owned()), backend: backend.filter(|value| !value.is_empty()),
        require: require.as_deref().map(words).unwrap_or_default(), prefer: prefer.filter(|value| !value.is_empty()).as_deref().map(words) };
    select(&selection, &backends()).ok().map(|row| row.backing_filename)
}
fn nanoseconds(facts: &EntryFacts) -> Option<i128> {
    let modified = facts.modified?;
    Some(match modified.duration_since(UNIX_EPOCH) {
        Ok(value) => value.as_nanos() as i128,
        Err(error) => -(error.duration().as_nanos() as i128),
    })
}

/// 📦️ Retires a finite chunk of already-admitted same-device regular files and returns the exact count.
pub fn retire_products_files(source: &str, unavailable: i32, stopped: &dyn Fn()->bool) -> Result<Vec<u8>, i32> {
    let deadline = Instant::now() + Duration::from_millis(LAW.milliseconds);
    let cancelled = || stopped() || Instant::now() >= deadline;
    let check = || if cancelled() { Err(130) } else { Ok(()) };
    let failed = || if cancelled() { 130 } else { 1 };
    check()?;
    if source.len() > LAW.request_bytes { return Err(unavailable); }
    let (request, _) = VALIDATOR.validate_document_observing(source, &Default::default(), &cancelled)
        .map_err(|_| if cancelled() { 130 } else { 2 })?;
    let field = |key: &str| request[key].as_str().ok_or(2);
    let workspace = Path::new(field("workspace")?);
    let image = Path::new(field("image")?);
    let namespace = Path::new(field("namespace")?);
    let backing = Path::new(field("backing")?);
    let source=Workspace::new(workspace).map_err(|_| unavailable)?;
    if source.read_opened_record(BACKEND_SOURCE,BACKEND_SCHEMA.len(),&cancelled).map_err(|_| failed())?.as_deref()!=Some(BACKEND_SCHEMA.as_bytes()){return Err(unavailable);}
    let platform=match std::env::consts::OS{"macos"=>"darwin","linux"=>"linux","windows"=>"win32",_=>return Err(unavailable)};
    let mut values: [Option<String>;3] = [None,None,None];
    for (index,key) in environment().iter().enumerate(){values[index]=match std::env::var_os(key){Some(value)=>Some(value.into_string().map_err(|_|unavailable)?),None=>None};}
    let selected=backing_name(platform,values).ok_or(unavailable)?;
    if relative_image(workspace, "products").as_deref() != Some(image)
        || relative_image(workspace, "leases").map(|path| path.join("m/data")).as_deref() != Some(namespace)
        || backing.parent() != Some(image)
        || backing.file_name().and_then(|name|name.to_str()) != Some(selected.as_str())
    { return Err(unavailable); }
    let named = |path:&Path| std::fs::canonicalize(path).ok().as_deref()==Some(path);
    if std::env::current_dir().ok().as_deref()!=Some(workspace) || !named(workspace) || !named(image) || !named(namespace) {
        return Err(unavailable);
    }

    let root = image.join("m");
    let keys=GraphStoreLeaseKeys::for_image(image).map_err(|_| unavailable)?;
    let writer=BorrowedWriter::bind(namespace,keys.image(),id(field("leaseIdentity")?).ok_or(2)?)
        .map_err(|_| if cancelled(){130}else{unavailable})?;
    let root_id=id(field("rootIdentity")?).ok_or(2)?;
    let backing_id=id(field("backingIdentity")?).ok_or(2)?;
    let backing_bytes=field("backingBytes")?.parse::<u64>().map_err(|_|2)?;
    let anchored=Workspace::new(&root).map_err(|_|failed())?;
    let image_directory=Workspace::new(image).map_err(|_|failed())?;
    for row in backends(){if row.backing_filename!=selected && image_directory.entry_facts(&row.backing_filename,&cancelled).map_err(|_|failed())?.is_some(){return Err(unavailable);}}
    let image_id=image_directory.root_identity().map_err(|_|failed())?;
    let receipt_name="image.json";
    let receipt=image_directory.entry_facts(receipt_name,&cancelled).map_err(|_|failed())?.ok_or(1)?;
    if receipt.directory||receipt.link_count()!=1||receipt.byte_length()==0||receipt.byte_length()>4096{return Err(1);}
    let require_receipt = || {
        let bytes=read_charge_record(&image_directory,receipt_name,4096,&receipt,&cancelled).map_err(|_|failed())?;
        if semio_framework_hash::sha256_hex(&bytes)!=field("receiptSha256")?{return Err(1);}
        Ok(())
    };
    require_receipt()?;
    #[cfg(target_os = "macos")]
    let mounted = if selected == "fixed.dmg" {
        let bytes=read_charge_record(&image_directory,receipt_name,4096,&receipt,&cancelled).map_err(|_|failed())?;
        let text=std::str::from_utf8(&bytes).map_err(|_|unavailable)?;
        let value=parse_bounded_buffer(text,JsonBufferBounds::for_bytes(4096),&cancelled).map_err(|_|failed())?;
        let filesystem=value["filesystemBytes"].as_u64().ok_or(unavailable)?;
        let maximum=value["maximumPhysicalBytes"].as_u64().ok_or(unavailable)?;
        Some(semio_framework_repo_cache_store::MountedGraphAttachment::observe(image,filesystem,maximum,deadline,&cancelled).map_err(|_|failed())?)
    } else { None };
    let custody = || {
        check()?;
        if source.read_opened_record(BACKEND_SOURCE,BACKEND_SCHEMA.len(),&cancelled).map_err(|_|failed())?.as_deref()!=Some(BACKEND_SCHEMA.as_bytes()){return Err(1);}
        if !named(image)||!named(namespace)||named_entry(image,&cancelled).map_err(|_|failed())?.physical_identity()!=image_id {
            return Err(1);
        }
        writer.check().map_err(|_|failed())?;
        #[cfg(target_os = "macos")]
        if let Some(attachment)=mounted.as_ref(){attachment.recheck(deadline,&cancelled).map_err(|_|failed())?;}
        for row in backends(){if row.backing_filename!=selected && image_directory.entry_facts(&row.backing_filename,&cancelled).map_err(|_|failed())?.is_some(){return Err(1);}}
        let root_facts=named_entry(&root,&cancelled).map_err(|_|failed())?;
        let backing_facts=named_entry(backing,&cancelled).map_err(|_|failed())?;
        if !root_facts.directory || root_facts.physical_identity()!=root_id
           || anchored.root_identity().ok()!=Some(root_id)
           || backing_facts.directory || backing_facts.link_count()!=1
           || backing_facts.physical_identity()!=backing_id || backing_facts.byte_length()!=backing_bytes
           || image_directory.entry_facts(receipt_name,&cancelled).map_err(|_|failed())?.as_ref()!=Some(&receipt)
        {return Err(1);}
        check()
    };
    custody()?;
    let candidates=request["rows"].as_array().ok_or(2)?;
    let mut seen=BTreeSet::new();
    let mut observed=Vec::with_capacity(candidates.len());
    for row in candidates {
        check()?;
        let field=|key: &str|row[key].as_str().ok_or(2);
        let suffix=field("path")?;
        if suffix.split_once('/').is_none_or(|(root,_)| !LAW.namespaces.iter().any(|name|name==root)) || !seen.insert(suffix) {
            return Err(2);
        }
        let relative=format!("{}/{suffix}",LAW.ledger);
        if semio_framework_filesystem_workspace::validate_relative(&relative).is_err(){return Err(unavailable);}
        let (parent, name)=relative.rsplit_once('/').ok_or(2)?;
        let parent_id=id(field("parentIdentity")?).ok_or(2)?;
        let directory=anchored.anchored_directory(parent,&cancelled).map_err(|_|failed())?;
        let facts=directory.entry_facts(name,&cancelled).map_err(|_|failed())?.ok_or(1)?;
        if directory.root_identity().ok()!=Some(parent_id) || facts.directory || facts.link_count()!=1
           || facts.physical_identity()!=id(field("identity")?).ok_or(2)? || root_id.0!=facts.physical_identity().0
           || root_id.0!=parent_id.0 || Some(facts.native_mode() as u64)!=row["mode"].as_u64()
           || Some(facts.byte_length())!=field("bytes")?.parse().ok()
           || nanoseconds(&facts)!=field("modified")?.parse().ok()
           || Some(facts.posix_changed_ns())!=field("changed")?.parse().ok()
        {return Err(1);}
        observed.push((relative,parent_id,facts));
    }
    for (relative,parent_id,facts) in &observed {
        custody()?;
        let (parent,name)=relative.rsplit_once('/').ok_or(2)?;
        let directory=anchored.anchored_directory(parent,&cancelled).map_err(|_|failed())?;
        if directory.root_identity().ok()!=Some(*parent_id){return Err(1);}
        writer.check().map_err(|_|failed())?;
        check()?;
        directory.retire_owned_file(name,facts).map_err(|_|failed())?;
    }
    custody()?;
    require_receipt()?;
    Ok(format!("{{\"version\":1,\"retired\":{}}}",observed.len()).into_bytes())
}

#[cfg(test)]
mod tests {
    use super::backing_name;
    #[test]
    fn products_backing_matches_platform() {
        let rows: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/products-backing.json")).unwrap();
        for row in rows.as_array().unwrap() {
            let actual = backing_name(row["platform"].as_str().unwrap(), [row["explicit"].as_str().map(str::to_owned),row["require"].as_str().map(str::to_owned),row["prefer"].as_str().map(str::to_owned)]);
            assert_eq!(actual.as_deref(), row["accepted"].as_str());
            assert_ne!(actual.as_deref(), row["rejected"].as_str());
        }
    }
}

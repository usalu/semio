//! 🏭️ Projects the authored workspace namespace contract to bounded runtime metadata.
use serde_json::Value;
use std::{fs, path::Path};

const POLICY: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/📦️workspaces/🧬️schema/🔣️.json";

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().expect(key)
}

fn number(value: &Value, key: &str) -> u64 {
    value[key].as_u64().expect(key)
}

fn atom(value: &str) -> bool {
    !value.is_empty() && !matches!(value, "." | "..") && !value.contains(['/', '\\', ':', '\0', '\r', '\n'])
}

fn pin(source: &Value, fields: &[&str]) -> Value {
    let Some((field, rest)) = fields.split_first() else { return serde_json::json!({"const": source}); };
    let value = source.get(*field).expect("declared namespace field");
    serde_json::json!({"type":"object","required":[field],"properties":{(*field):pin(value, rest)}})
}

/// 🪶️ The pinned subtrees of a declaration alone: the compatibility check compares only these, so embedding the whole document would only inflate the generated source.
fn projection(document: &Value, paths: &[&[&str]]) -> String {
    let mut out = Value::Object(Default::default());
    for path in paths {
        let mut source = document;
        let mut target = &mut out;
        for (depth, key) in path.iter().enumerate() {
            source = source.get(*key).expect("declared namespace field");
            target = target.as_object_mut().expect("projection object").entry(*key).or_insert_with(|| if depth + 1 == path.len() { source.clone() } else { Value::Object(Default::default()) });
        }
    }
    out.to_string()
}

pub(super) fn write_namespace_metadata(root: &Path, output: &Path) {
    let mut files = Vec::new();
    let mut read = |relative: &str, paths: &[&[&str]]| -> Value {
        assert!(relative.split('/').all(atom), "relative namespace metadata path");
        let path = root.join(relative);
        println!("cargo:rerun-if-changed={}", path.display());
        let bytes = fs::read_to_string(path).expect("read namespace metadata");
        let document = serde_json::from_str(&bytes).expect("parse namespace metadata");
        let pins = paths.iter().map(|fields| pin(&document, fields)).collect::<Vec<_>>();
        let schema = serde_json::json!({"allOf":pins}).to_string();
        semio_framework_schema_validator::OwnedJsonSchemaValidator::compile(&schema)
            .expect("generated namespace declaration").validate_json(&bytes)
            .unwrap_or_else(|error| panic!("ambiguous namespace declaration {relative}: {error}"));
        let digest = semio_framework_hash::sha256_hex(bytes.as_bytes());
        let pinned = serde_json::to_string(paths).expect("pinned namespace paths");
        let kept = projection(&document, paths);
        files.push(format!("Declaration {{ path: {relative:?}, digest: {digest:?}, schema: {schema:?}, source: {kept:?}, paths: {pinned:?}, validator: std::sync::OnceLock::new() }},\n"));
        document
    };
    let schema = read(POLICY, &[
        &["$schema"], &["$defs", "Protocol"], &["$defs", "PackageName"],
        &["$defs", "WorkspacePath"], &["$defs", "WorkspaceManifest"],
        &["$defs", "PackageManifest"], &["$defs", "NamespaceClassification"], &["$defs", "NamespaceObservation"],
    ]);
    let policy = &schema["$defs"]["Protocol"]["const"];
    let endpoint = text(policy, "directory");
    let maximum_path = number(policy, "maximumPathLength");
    let observation_ms = number(&schema["$defs"]["NamespaceObservation"]["const"], "maximumMilliseconds");
    assert!(policy["version"] == 1 && endpoint == "node_modules" && maximum_path == 256);
    let maximum_workspaces = number(policy, "maximumWorkspaces");
    let maximum_manifest = number(policy, "maximumManifestBytes");
    assert!((1..=4096).contains(&maximum_workspaces) && (1..=1 << 20).contains(&maximum_manifest));
    assert_eq!(policy["packageNamePattern"], schema["$defs"]["PackageName"]["pattern"]);
    assert_eq!(policy["reservedNamePattern"], schema["$defs"]["PackageName"]["not"]["pattern"]);
    let managed = &policy["managed"];
    let source = read(text(managed, "sourceSchema"), &[&["$defs","SourceNamespaceClassificationProtocol","const"], &["$defs","SourceOwnerReady"]]);
    let protocol = &source["$defs"]["SourceNamespaceClassificationProtocol"]["const"];
    let prefix = number(protocol, "generationPrefixUnits");
    let receipt = text(protocol, "receiptName");
    let maximum_receipt = number(protocol, "maximumReceiptBytes");
    assert!(protocol["version"] == 1 && protocol["rootEndpoint"] == endpoint && protocol["rootScope"] == "."
        && ["authority", "readiness", "contentObserved"].iter().all(|key| protocol[*key] == false)
        && (1..=64).contains(&prefix) && atom(receipt) && (1..=32 << 20).contains(&maximum_receipt));

    let consumer = read(text(managed, "consumerSchema"), &[&["$schema"], &["$defs","Protocol"], &["$defs","Consumer"], &["$defs","Generation"], &["$defs","Link"]]);
    let consumer_protocol = &consumer["$defs"]["Protocol"]["const"];
    let consumer_directory = text(consumer_protocol, "directory");
    let consumer_neutral = text(consumer_protocol, "neutralRoot");
    let consumer_suffix = text(consumer_protocol, "suffix");
    let consumer_id = number(consumer_protocol, "idUnits");
    let maximum_consumer = number(consumer_protocol, "maximumBytes");
    assert!(consumer_protocol["version"] == 1 && [consumer_directory, consumer_neutral, consumer_suffix].into_iter().all(atom)
        && (1..=64).contains(&consumer_id) && (1..=maximum_manifest).contains(&maximum_consumer));
    let consumer_record = serde_json::json!({"$ref":"#/$defs/Consumer","$defs":{
        "Consumer":consumer["$defs"]["Consumer"], "Generation":consumer["$defs"]["Generation"], "Link":consumer["$defs"]["Link"]
    }}).to_string();
    semio_framework_schema_validator::OwnedJsonSchemaValidator::compile(&consumer_record).expect("generated consumer record");

    let managers = text(managed, "managerDirectory");
    let selection = read(&format!("{managers}/🔣️policy.json"), &[&["version"], &["selection","javascript"]]);
    let selected = text(&selection["selection"], "javascript");
    let catalog = read(&format!("{managers}/🔣️catalog.json"), &[&["version"], &["adapters",selected]]);
    let adapter = text(&catalog["adapters"], selected);
    assert!(selection["version"] == 1 && catalog["version"] == 1 && atom(adapter));
    let manager = read(&format!("{managers}/{adapter}/🔣️.json"), &[&["version"], &["id"], &["ecosystem"], &["generationDirectory"], &["installed","containers"]]);
    let generation = text(&manager, "generationDirectory");
    assert!(manager["version"] == 1 && manager["id"] == selected && manager["ecosystem"] == "javascript"
        && atom(generation) && manager["installed"]["containers"].as_array().expect("installed containers").iter().any(|entry| entry == endpoint));
    let budget = read(text(managed, "budgetPolicy"), &[&["partitions","dependencies","directory"]]);
    let directory = text(&budget["partitions"]["dependencies"], "directory");
    let native = read(text(managed, "nativeSchema"), &[&["definitions","ImageProtocol","const","mountDirectory"]]);
    let mount = text(&native["definitions"]["ImageProtocol"]["const"], "mountDirectory");
    assert!(directory.split('/').all(atom) && atom(mount));
    let store = format!("{directory}/{mount}/{generation}");
    let ready = source["$defs"]["SourceOwnerReady"].to_string();
    let count = files.len();
    let files = files.concat();
    fs::write(output.join("ns.rs"), format!(
        "static DOCUMENTS: [Declaration; {count}] = [\n{files}];\n\
         const ENDPOINT: &str = {endpoint:?};\n\
         const OBSERVATION_MS: u64 = {observation_ms};\n\
         const MAX_PATH: usize = {maximum_path};\n\
         const MAX_WORKSPACES: usize = {maximum_workspaces};\n\
         const MAX_MANIFEST: u64 = {maximum_manifest};\n\
         const PREFIX: usize = {prefix};\n\
         const RECEIPT: &str = {receipt:?};\n\
         const MAX_RECEIPT: u64 = {maximum_receipt};\n\
         const STORE: &str = {store:?};\n\
         const READY: &str = {ready:?};\n\
         const CONSUMER_DIRECTORY: &str = {consumer_directory:?};\n\
         const CONSUMER_NEUTRAL: &str = {consumer_neutral:?};\n\
         const CONSUMER_SUFFIX: &str = {consumer_suffix:?};\n\
         const CONSUMER_ID: usize = {consumer_id};\n\
         const MAX_CONSUMER: u64 = {maximum_consumer};\n\
         const CONSUMER_RECORD: &str = {consumer_record:?};\n"
    )).expect("write compact workspace namespace metadata");
}

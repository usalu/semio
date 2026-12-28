from pathlib import Path
import base64
from copy import deepcopy
import json
import re
import subprocess
import sys
import tempfile

ticket = Path(__file__).parent.resolve()
root = Path.cwd()
build = Path(sys.argv[1]).resolve()
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
production = root / "✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📸️snapshot/📇️kind-catalogs-and-shipped-kinds/🦀️.rs"
case = json.loads((ticket / "🔣️puzzle2d-catalog-overlay.json").read_text())
serializer = root / "✏️s/🔌️plugins/🧱️block/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🧩️puzzle/🦀️.rs"
receiver = root / "✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖌️session/🦀️.rs"
records = root / "✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧱️records/🦀️.rs"
diff = records.parent.parent / "🔺️diff" / "🦀️.rs"
retained_diff = diff.parent / "🧳️retained" / "🦀️.rs"
node_labels = production.parent.parent / "🏷️node-labels-ids-and-placement-geometry" / "🦀️.rs"
host_sync = production.parent.parent / "🔁️host-sync-and-ui-scopes" / "🦀️.rs"
key_protocol = root / "🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/🪜️list-editor/🔀️diff/🦀️.rs"

def section(path, start, end):
    source = path.read_text()
    i = source.index(start)
    return source[i:source.index(end, i)]
shim = r'''
use semio_framework_pack_json::{Value, json, to_dsl_value};
use semio_framework_value::{DslValue, FromValue, ToValue};
use std::mem::size_of;
use semio_framework_value::paged::Utf8Text;
use std::task::Poll;
extern crate self as protocol;
__KEY_PROTOCOL__
extern crate self as semio_framework_graph_manifest;
extern crate self as semio_s_artifact_block_2d_model;
type Text = semio_framework_value::paged::PagedUtf8<{ usize::MAX }>;
pub struct Block2dSnapshot { pub node_kind: Identity, pub presentation: BlockStyle, pub handle_kinds: Vec<HandleKind>, pub handles: Vec<Handle>, pub compatibility: Vec<Rule>, pub attributes: Vec<Attribute>, pub authors: Vec<Author> }
pub struct Identity { pub id: String, pub name: String, pub label: String, pub description: String, pub unit: Option<String>, pub icon: Option<String>, pub variant: Option<String> }
pub struct BlockStyle { pub shape: Option<String>, pub radius: Option<f64>, pub width: Option<f64>, pub height: Option<f64>, pub color: Option<String>, pub icon_kind: Option<String> }
pub struct HandleKind { pub id: String, pub name: String, pub label: String, pub color: String, pub default_wire_kind: String }
pub struct Handle { pub id: String, pub handle_kind: String, pub angle: f64, pub radius: f64 }
pub struct Attribute { pub key: String, pub value: String, pub definition: Option<String> }
pub struct Author { pub id: String, pub name: String, pub email: Option<String> }
pub struct Rule { pub id: String, pub bidirectional: bool, pub source: String, pub target: String }
#[path = "__SERIALIZER__"] mod producer;
mod receiver {
    use crate::*;
    __RECEIVER__
    __FILE_DECODER__
    __CATALOG_UPSERT__

    use receiver_records::Puzzle2dKindCompatibility as Row;
    #[derive(Default)]
    pub struct Catalogs { pub handles: semio_framework_value_persistent::list::PagedList<receiver_records::Puzzle2dCatalogHandleKind, { usize::MAX }> }
    pub enum Edit { Remove(Row), Insert(Row, Option<usize>) }
    #[derive(Default)]
    pub struct Puzzle2dImportJob {
        pub compatibility: Vec<Row>,
        pub mutations: Vec<Edit>,
        pub catalog_owner: Option<Text>,
        pub catalogs: Catalogs,
        pub catalog_changed: bool,
        compatibility_cursor: usize,
        handle_kind_cursor: usize,
    }
    impl Puzzle2dImportJob {
        fn push_mutation(&mut self, edit: Edit) -> Result<(), &'static str> {
            self.mutations.push(edit);
            Ok(())
        }
        __RULE_PLAN__
        pub fn plan(&mut self, row: Row) -> Result<(), &'static str> { self.plan_compatibility(row) }
        pub fn plan_handle(&mut self, row: &Value) -> Result<(), &'static str> {
            let row = puzzle2d_import_handle_kind(row).ok_or("malformed handle kind")?;
            self.plan_handle_kind(row)
        }
        pub fn finish(&mut self) {
            while self.remove_stale_handle_kind() {}
            self.handle_kind_cursor = 0;
            while let Some(index) = self.next_owned_compatibility() {
                self.remove_compatibility(index).unwrap();
            }
            self.compatibility_cursor = 0;
        }
    }

    fn disconnect_kind_compatibility(row: &Row) -> Edit { Edit::Remove(row.clone()) }
    fn connect_kind_compatibility(row: Row, at: Option<usize>) -> Edit { Edit::Insert(row, at) }

}

extern crate self as semio_s_artifact_puzzle_2d_snapshot;

#[derive(Clone)]
pub struct KindDef { pub id: String, pub name: String, pub presentation: Option<DslValue> }
pub struct Manifest { pub port_kinds: Vec<KindDef>, pub wire_kinds: Vec<KindDef>, pub edge_kinds: Vec<KindDef>, pub node_kinds: Vec<KindDef> }
static MANIFEST: std::sync::OnceLock<Value> = std::sync::OnceLock::new();
pub mod standards { pub mod v1 { pub mod subsets { pub mod any { pub mod schema { pub mod graph_manifest {
    use crate::*;
    pub fn manifest_by_id(id: &str) -> Option<Manifest> {
        let value = MANIFEST.get()?;
        if value["id"].as_str()? != id { return None }
        let rows = |key: &str| value[key].as_array().unwrap().iter().map(|row| KindDef {
            id: row["id"].as_str().unwrap().into(), name: row["name"].as_str().unwrap().into(),
            presentation: row.get("presentation").map(to_dsl_value),
        }).collect();
        Some(Manifest { port_kinds: rows("portKinds"), wire_kinds: rows("wireKinds"), edge_kinds: rows("edgeKinds"), node_kinds: rows("nodeKinds") })
    }
}}}}}}
pub mod receiver_records {
    use crate::*;
    use semio_framework_value::paged::PagedUtf8;
    #[derive(Debug,Default,PartialEq)]
    pub struct Puzzle2dNodeKindPresentation { pub shape: Option<Text>, pub radius: Option<f64>, pub width: Option<f64>, pub height: Option<f64>, pub color: Option<Text>, pub icon_kind: Option<Text> }
    pub struct Puzzle2dHandleTemplate { pub id: Text, pub name: Text, pub label: Text, pub description: Text, pub icon: Text, pub handle_kind: Option<Text>, pub angle: f64, pub t: Option<f64>, pub mandatory: Option<bool>, pub radius: Option<f64> }
    #[derive(semio_framework_value::FromValue)]
    pub struct Puzzle2dAttribute { pub id: Text, pub key: Text, pub value: Text, #[value(default)] pub definition: Option<Text> }
    #[derive(semio_framework_value::FromValue)]
    pub struct Puzzle2dAuthor { pub id: Text, pub name: Text, #[value(default)] pub email: Option<Text> }
    #[derive(Debug,Clone,PartialEq)]
    pub struct Puzzle2dCatalogHandleKind {
        pub id: Text, pub code: Option<Text>, pub name: Option<Text>, pub label: Option<Text>,
        pub order: Option<i32>, pub compatible_with: Vec<Text>, pub description: Text,
        pub icon: Text, pub color: Text, pub default_wire_kind: Text, pub catalog_id: Option<Text>,
    }
    pub struct Puzzle2dCatalogNodeKind { pub id: Text, pub label: Text, pub name: Text, pub description: Text, pub icon: Option<Text>, pub image: Text, pub unit: Option<Text>, pub is_abstract: bool, pub base_kinds: Vec<Text>, pub representations: Vec<()>, pub handles: Vec<Puzzle2dHandleTemplate>, pub attributes: Vec<Puzzle2dAttribute>, pub authors: Vec<Puzzle2dAuthor>, pub presentation: Option<Puzzle2dNodeKindPresentation>, pub variant: Option<Text> }
    use semio_framework_value as value_derive;
    __VALIDATORS__
    __RULE_RECORD__
    use crate::{RetainedKeyByteCursor, RetainedKeyBytes, retained_pair_key_byte as kind_pair_key_byte, retained_pair_key_byte_step as kind_pair_key_byte_step, retained_pair_key_len as kind_pair_key_len};
    __RULE_IDENTITY__
    __DIFF_KEY__
}
pub mod editor { pub mod puzzle2d { pub mod terminology {
    pub struct Lexicon { pub kind: &'static str }
    pub fn puzzle2d_localized(build: impl FnOnce(Lexicon) -> &'static str) -> &'static str { build(Lexicon { kind: "Kind" }) }
}}}
const PUZZLE2D_NODE_KIND_OPTIONS_MAX: usize = 96;
struct LocalizedLabel;
impl LocalizedLabel { fn data(s: &str) -> &str { s } }
struct ActionArgOption { value: String }
impl ActionArgOption { fn new(id: &str, _: &str) -> Self { Self { value: id.into() } } }
struct ActionArgDef;
impl ActionArgDef {
    fn select(_: &str, _: &str, _: Vec<ActionArgOption>) -> Self { Self }
    fn required(self) -> Self { self }
    fn default_value(self, _: &str) -> Self { self }
}
fn set_member(target: &mut Value, key: &str, value: Value) { target.as_object_mut().unwrap().insert(key, value); }
fn board_snapshot_nodes(s: &Value) -> &[Value] { s.get("nodes").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default() }
fn board_snapshot_edges(s: &Value) -> &[Value] { s.get("edges").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default() }
fn kind_catalog_entries<'a>(s: &'a Value, key: &str) -> Option<&'a [Value]> { s.get("meta")?.get("kindCatalogs")?.get(key)?.as_array().map(Vec::as_slice) }
#[path = "__PROD__"] mod catalog;
__HANDLE_LABEL__
use catalog::board_kind_catalogs_or_inferred;
__HOST_CATALOGS__
fn parse(value: &str) -> Value { semio_framework_pack_json::parse(value, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap() }
fn main() {
    let source = std::fs::read_to_string(std::env::args_os().nth(1).unwrap()).unwrap();
    let fixture = parse(&source);
    MANIFEST.set(fixture["manifest"].clone()).unwrap();
    let snapshot = &fixture["snapshot"];
    let catalog = catalog::board_kind_catalogs_json(snapshot).map(|s| parse(&s));
    let derived = catalog::board_kind_catalogs_json_or_inferred(snapshot).map(|s| parse(&s));
    let picker = catalog::puzzle2d_node_kind_rows(snapshot);
    let cleared = parse(&puzzle2d_host_catalogs_json(&json!({"nodes":[],"edges":[],"meta":{}})));
    for key in ["handleKinds", "wireKinds", "nodeKinds", "edgeKinds"] {
        assert_eq!(cleared[key], Value::Array(Vec::new()));
    }

    let transferred = fixture.get("blockPresentation").map(|style| {
        let optional_text = |key| style.get(key).and_then(Value::as_str).map(str::to_owned);
        let metadata = &fixture["catalogMetadata"];
        type Json = Value;
        let text = |row: &Json, key: &str| row[key].as_str().unwrap_or_default().to_owned();
        let optional_field = |row: &Json, key: &str| row.get(key).and_then(Value::as_str).map(str::to_owned);
        let source = Block2dSnapshot {
            node_kind: Identity { id: "block.α".into(), name: "Block".into(), label: "Authored".into(), description: "Exact".into(), unit: Some(String::new()), icon: None, variant: optional_field(metadata, "variant") },
            presentation: BlockStyle { shape: optional_text("shape"), radius: style["radius"].as_f64(), width: style["width"].as_f64(), height: style["height"].as_f64(), color: optional_text("color"), icon_kind: optional_text("iconKind") },
            handle_kinds: vec![HandleKind {
                id: "port".into(), name: text(metadata, "handleName"), label: "Joint".into(),
                color: "#b27344".into(), default_wire_kind: "link".into(),
            }],
            attributes: metadata["attributes"].as_array().unwrap().iter().map(|row| Attribute {
                key: text(row, "key"), value: text(row, "value"), definition: optional_field(row, "definition"),
            }).collect(),
            authors: metadata["authors"].as_array().unwrap().iter().map(|row| Author {
                id: text(row, "id"), name: text(row, "name"), email: optional_field(row, "email"),
            }).collect(),
            compatibility: vec![Rule { id: "rule-door-α".into(), bidirectional: true, source: "joint.α".into(), target: "joint.α".into() }],
            handles: vec![Handle { id: "east.α".into(), handle_kind: "port".into(), angle: -1.25, radius: 31.0 }],
        };
        let manifest = producer::puzzle2d_manifest_fragment(&source);
        let rules = manifest["kindCompatibility"].as_array().unwrap();
        let authored = fixture["catalogTransfer"]["catalog"]["kindCompatibility"].as_array().unwrap();
        assert_eq!(rules.len(), authored.len());
        let parse_rule = |row: &Value| receiver_records::Puzzle2dKindCompatibility::from_value(row.to_value()).unwrap();
        let mut original = parse_rule(&rules[0]);
        assert_eq!(original.catalog_id.as_ref().map(Text::to_string_owner).as_deref(), manifest["id"].as_str());
        assert_eq!(manifest["blockCatalog"].as_bool(), Some(true));
        original.catalog_id = None;
        assert_eq!(original, parse_rule(&authored[0]));
        let mut renamed = original.clone();
        renamed.id = fixture["compatibilityIdentity"]["renamed"].as_str().map(Text::from);
        renamed.bidirectional = !original.bidirectional;
        let neighbor = parse_rule(&json!({"source":"other","target":"joint.α","specificity":"handle"}));
        let mut plan = receiver::Puzzle2dImportJob::default();
        plan.compatibility = vec![neighbor.clone(), original.clone()];
        plan.plan(original.clone()).unwrap();
        assert!(plan.mutations.is_empty());
        plan.plan(renamed.clone()).unwrap();
        assert_eq!(plan.compatibility, [neighbor.clone(), renamed.clone()]);
        assert!(matches!(&plan.mutations[..], [
            receiver::Edit::Remove(old),
            receiver::Edit::Insert(row, Some(1)),
        ] if old == &original && row == &renamed));
        let mut created = receiver::Puzzle2dImportJob::default();
        created.compatibility = vec![neighbor];
        created.plan(original.clone()).unwrap();
        assert!(matches!(&created.mutations[..], [receiver::Edit::Insert(row, Some(1))] if row == &original));
        let kind = receiver::puzzle2d_import_node_kind(&manifest["nodeKinds"][0]).unwrap();
        let style = kind.presentation.unwrap();
        let handle = &kind.handles[0];
        let port_kind = receiver::puzzle2d_import_handle_kind(&manifest["portKinds"][0]).unwrap();
        assert_eq!(port_kind.catalog_id.as_ref().map(Text::to_string_owner).as_deref(), manifest["id"].as_str());
        assert_eq!(manifest["nodeKinds"][0]["attributes"], metadata["attributes"]);
        assert_eq!(manifest["nodeKinds"][0]["authors"], metadata["authors"]);
        let attributes: Vec<_> = kind.attributes.iter().map(|row| json!({"key":row.key.to_string_owner(),"value":row.value.to_string_owner(),"definition":row.definition.as_ref().map(Text::to_string_owner)})).collect();
        let authors: Vec<_> = kind.authors.iter().map(|row| json!({"id":row.id.to_string_owner(),"name":row.name.to_string_owner(),"email":row.email.as_ref().map(Text::to_string_owner)})).collect();
        let invalid = json!({"id":"bad","presentation":{"shape":"rectangle","width":0.0}});
        let malformed = json!({"id":"bad","presentation":{"width":"73.875"}});
        assert!(receiver::puzzle2d_import_node_kind(&invalid).is_none());
        assert!(receiver::puzzle2d_import_node_kind(&malformed).is_none());
        json!({
           "shape": style.shape.map(|s| s.to_string_owner()), "radius": style.radius, "width": style.width, "height": style.height,
           "color": style.color.map(|s| s.to_string_owner()), "iconKind": style.icon_kind.map(|s| s.to_string_owner()),
           "label": kind.label.to_string_owner(), "description": kind.description.to_string_owner(), "unit": kind.unit.as_ref().map(Text::to_string_owner),
           "variant": kind.variant.as_ref().map(Text::to_string_owner), "attributes": attributes, "authors": authors,
           "handleName": port_kind.name.as_ref().map(Text::to_string_owner), "handleLabel": port_kind.label.as_ref().map(Text::to_string_owner),
           "handle": {"id": handle.id.to_string_owner(), "angle": handle.angle, "radius": handle.radius },
        })
    });
    let portability = fixture.get("catalogTransfer").map(|case| {
        let catalog = &case["catalog"];
        let text = catalog.to_string();
        let file = |text: &str| receiver::parse_puzzle2d_catalog_json(text, true);
        let boundary = text.clone() + &" ".repeat(receiver::PUZZLE2D_CATALOG_FILE_BYTES - text.len());
        assert_eq!(&file(&boundary).unwrap(), catalog);
        assert!(file(&(boundary + " ")).is_err());
        assert_eq!(&file(&format!("\u{feff}{text}")).unwrap(), catalog);
        assert!(file(r#"{"schema":"manifest","schema":"manifest","nodeKinds":[{"id":"one"}]}"#).is_err());
        assert!(file(r#"{"schema":"board.ports.directed.v1","nodes":[]}"#).is_err());
        assert!(file(r#"{"schema":"manifest","nodeKinds":[]}"#).is_err());
        assert!(file(r#"{"schema":"manifest","objectKinds":[{"id":"foreign"}]}"#).is_err());
        let oversized = json!({"schema":"manifest","nodeKinds":vec![json!({"id":"kind"});65]});
        assert!(file(&oversized.to_string()).is_err());
        let kind = receiver::puzzle2d_import_node_kind(&file(&text).unwrap()["nodeKinds"][0]).unwrap();
        let style = kind.presentation.unwrap();
        assert_eq!(kind.authors.len(), 2);
        assert!(kind.authors[0].email.is_none());
        assert_eq!(kind.authors[1].email.as_ref().map(Text::to_string_owner), Some(String::new()));
        assert_eq!(kind.attributes.iter().map(|attribute| attribute.value.to_string_owner()).collect::<Vec<_>>(), ["dark", "gloss"]);
        assert_eq!(kind.unit.as_ref().map(Text::to_string_owner), Some(String::new()));
        assert_eq!(kind.variant.as_ref().map(Text::to_string_owner).as_deref(), fixture["catalogMetadata"]["variant"].as_str());
        json!({"id":kind.id.to_string_owner(),"width":style.width,"height":style.height,"handleId":kind.handles[0].id.to_string_owner()})
    });
    if let Some(case) = fixture.get("catalogOwnership") {
        let read_rules = |value: &Value| value.as_array().unwrap().iter().map(|row| receiver_records::Puzzle2dKindCompatibility::from_value(row.to_value()).unwrap()).collect::<Vec<_>>();
        type Key = receiver_records::Puzzle2dKindCompatibilityKey;
        let key = |row: &receiver_records::Puzzle2dKindCompatibility| Key {
            source: row.source.clone(), target: row.target.clone(), catalog_id: row.catalog_id.clone(), rule_id: row.id.clone(),
        };
        let rows = read_rules(&case["beforeRevision"]);
        let changed = read_rules(&case["afterRevision"]);
        assert_ne!(key(&rows[0]), key(&rows[2]));
        assert_eq!(key(&rows[1]), key(&changed[0]));
        assert_eq!(std::collections::BTreeSet::from_iter(rows.iter().map(key)).len(), 3);
        assert_eq!(rows.iter().chain(&changed).map(key).collect::<std::collections::HashSet<_>>().len(), 3);
        let long_owner = "🧱α".repeat(1500);
        let long_id = "ω土".repeat(1500);
        let long_row = receiver_records::Puzzle2dKindCompatibility {
            catalog_id: Some(long_owner.as_str().into()), id: Some(long_id.as_str().into()), ..rows[0].clone()
        };
        let long_key = key(&long_row);
        let mut cursor = RetainedKeyByteCursor::default();
        let mut stepped = Vec::new();
        let mut pending = 0;
        for at in 0..long_row.key_len() {
            loop {
                match long_row.key_byte_step(at, &mut cursor) {
                    Poll::Ready(byte) => { stepped.push(byte); break }
                    Poll::Pending => pending += 1,
                }
            }
        }
        let direct = (0..long_key.key_len()).map(|at| long_key.key_byte(at)).collect::<Vec<_>>();
        let mut framed = vec![1];
        framed.extend((long_owner.len() as u64).to_be_bytes());
        framed.extend(long_owner.as_bytes());
        framed.extend(long_id.as_bytes());
        assert_eq!(direct, framed);
        assert_eq!(stepped, direct);
        assert!(pending > 1);
        let mut plan = receiver::Puzzle2dImportJob::default();
        let style_row = |r: &receiver_records::Puzzle2dCatalogHandleKind| json!({
            "id": r.id.to_string_owner(), "name": r.name.as_ref().map(Text::to_string_owner),
            "label": r.label.as_ref().map(Text::to_string_owner), "catalogId": r.catalog_id.as_ref().map(Text::to_string_owner),
            "color": r.color.to_string_owner(), "defaultWireKind": r.default_wire_kind.to_string_owner()
        });
        let scoped_style_projection = |plan: &receiver::Puzzle2dImportJob, expected: &[Value]| {
            let mut rows: Vec<_> = plan.catalogs.handles.iter().map(style_row).collect();
            rows.push(json!({"id":"port.x","label":"Ambient socket","color":"#121212","defaultWireKind":"link.ambient"}));
            let board = json!({"meta":{"manifestId":fixture["manifest"]["id"],"kindCatalogs":{"handles":rows}}});
            let projection = parse(&catalog::board_kind_catalogs_json(&board).unwrap());
            let styles = projection["handleKinds"].as_array().unwrap();
            let owned: Vec<_> = styles.iter().filter(|row| row.get("nodeKind").is_some()).collect();
            assert_eq!(owned.len(), expected.len());
            for (row,wanted) in owned.iter().zip(expected) {
                assert_eq!(row["nodeKind"], wanted["catalogId"]);
                assert_eq!(row["id"], wanted["id"]);
                assert_eq!(row["name"], wanted["name"]);
                assert_eq!(row["color"], wanted["presentation"]["color"]);
                assert_eq!(row["defaultWireKind"], wanted["presentation"]["defaultWireKind"]);
                let id = wanted["id"].as_str().unwrap();
                let owner = wanted["catalogId"].as_str().unwrap();
                assert_eq!(puzzle2d_handle_kind_label(&board, Some(owner), id), wanted["label"].as_str().unwrap());
            }
            assert!(styles.iter().any(|row| row["id"].as_str() == Some("port.x") && row.get("nodeKind").is_none() && row["name"].as_str() == Some("Ambient socket")));
            assert_eq!(puzzle2d_handle_kind_label(&board, Some("unrelated.node"), "port.x"), "Ambient socket");
        };
        for (request, expected) in [
            ("first", None),
            ("second", Some("beforeRevision")),
            ("first", Some("beforeRevision")),
            ("reviseFirst", Some("afterRevision")),
            ("clearFirst", Some("afterClear")),
        ] {
            let payload = receiver::parse_puzzle2d_catalog_json(&case[request].to_string(), true).unwrap();
            plan.catalog_owner = payload["id"].as_str().map(Text::from);
            plan.catalog_changed = false;
            for row in payload["portKinds"].as_array().unwrap() {
                plan.plan_handle(row).unwrap();
            }
            for row in read_rules(&payload["kindCompatibility"]) {
                plan.plan(row).unwrap();
            }
            plan.finish();
            if let Some(outcome) = expected {
                assert_eq!(plan.compatibility, read_rules(&case[outcome]), "{request}");
                let handles = case[format!("{outcome}Handles").as_str()].as_array().unwrap();
                scoped_style_projection(&plan, handles);
                if request == "first" {
                    assert!(plan.mutations.is_empty());
                    assert!(!plan.catalog_changed);
                }
            }
            if request == "clearFirst" {
                assert!(plan.mutations.iter().all(|edit| matches!(edit, receiver::Edit::Remove(row) if row.catalog_id == plan.catalog_owner)));
            }
            plan.mutations.clear();
        }
        let mut duplicate = receiver::Puzzle2dImportJob::default();
        duplicate.catalog_owner = case["first"]["id"].as_str().map(Text::from);
        let row = read_rules(&case["first"]["kindCompatibility"])[0].clone();
        duplicate.plan(row.clone()).unwrap();
        assert_eq!(duplicate.plan(row), Err("puzzle2d.catalog.duplicate-rule-id"));
        let port = &case["first"]["portKinds"][0];
        duplicate.plan_handle(port).unwrap();
        assert_eq!(duplicate.plan_handle(port), Err("puzzle2d.catalog.duplicate-handle-kind-id"));
        assert!(receiver::parse_puzzle2d_catalog_json(r#"{"schema":"manifest","id":"a","blockCatalog":true,"nodeKinds":[{"id":"b"}],"kindCompatibility":[]}"#, true).is_err());
    }
    println!("{}", json!({ "catalog": catalog, "derived": derived, "picker": picker, "transferred": transferred, "portability": portability }));
}
'''
with tempfile.TemporaryDirectory(prefix="2d-overlay-", dir=generated) as d:
    work = Path(d)
    libraries = work / "lib"
    libraries.mkdir()
    for artifact in build.glob("*/*/out/*"):
        if artifact.suffix in {".rlib", ".rmeta", ".dylib", ".so", ".dll", ".a"}:
            link = libraries / artifact.name
            if not link.exists():
                link.symlink_to(artifact)
    args = ["rustc", "--edition=2024", "-Awarnings", "-L", f"dependency={libraries}"]
    for dependency in ["semio-framework-pack-json", "semio-framework-value", "semio-framework-value-persistent"]:
        rust_name = dependency.replace("-", "_")
        candidates = sorted((build / dependency).glob(f"*/*/lib{rust_name}-*.rlib"))
        candidates = [path for path in reversed(candidates) if path.with_suffix(".rmeta").exists()]
        if dependency == "semio-framework-pack-json":
            artifact = candidates[0]
            metadata = subprocess.check_output(["rustc", "-Z", "ls=all", str(artifact.with_suffix(".rmeta"))], text=True)
            value_hash = re.search(r"semio_framework_value-[0-9a-f]+ hash ([0-9a-f]+)", metadata)[1]
        else:
            wanted_hash = value_hash if dependency == "semio-framework-value" else persistent_hash
            artifact = next(path for path in candidates if wanted_hash in subprocess.check_output(["rustc", "-Z", "ls=root", str(path.with_suffix(".rmeta"))], text=True))
            if dependency == "semio-framework-value":
                metadata = subprocess.check_output(["rustc", "-Z", "ls=all", str(artifact.with_suffix(".rmeta"))], text=True)
                persistent_hash = re.search(r"semio_framework_value_persistent-[0-9a-f]+ hash ([0-9a-f]+)", metadata)[1]
        args += ["--extern", f"{rust_name}={artifact}", "--extern", f"{rust_name}={artifact.with_suffix('.rmeta')}"]
    rust = work / "probe.rs"
    live_receiver = section(receiver, "fn puzzle2d_import_text", "#[cfg(test)]")
    live_receiver += section(receiver, "fn puzzle2d_import_handle_kind", "fn puzzle2d_import_edge_kind")
    live_receiver = live_receiver.replace("crate::standards::v1::subsets::any::schema::records", "crate::receiver_records")
    live_receiver = live_receiver.replace("semio_framework_value_persistent::list::PagedList<T, { usize::MAX }>", "Vec<T>")
    live_receiver = live_receiver.replace("fn puzzle2d_import_node_kind", "pub fn puzzle2d_import_node_kind").replace("fn puzzle2d_import_handle_kind", "pub fn puzzle2d_import_handle_kind")
    validators = section(records, "pub fn puzzle2d_positive", "/// 🗃️ A selection target").rstrip() + "\n" + section(records, "pub fn puzzle2d_presentation_invariant", "/// 📚️ Kind catalogue bounds")
    limits = section(receiver, "const PUZZLE2D_IMPORT_SEMANTIC_ITEMS", "const PUZZLE2D_IMPORT_DECODED_ITEMS")
    fields = section(receiver, "const PUZZLE2D_IMPORT_ROOT_KEYS", "pub const PUZZLE2D_CATALOG_FILE_BYTES")
    decoder = section(receiver, "pub const PUZZLE2D_CATALOG_FILE_BYTES", "fn puzzle2d_catalog_file").replace("fn parse_puzzle2d_catalog_json", "pub fn parse_puzzle2d_catalog_json")
    rule_record = section(records, "pub enum Puzzle2dCompatSpecificity", "/// 🏷️ Key/value attribute")
    rule_record = "#[derive(Clone, Copy, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue)]\n#[value(rename_all = \"lowercase\")]\n" + rule_record
    rule_record = re.sub(r", semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree|#\[canonical_json\(owner=semio_framework_pack_json\)\]\n", "", rule_record)
    catalog_upsert = section(receiver, "fn puzzle2d_upsert_catalog_row", "fn puzzle2d_rewrite_value_fits")
    handle_label = section(node_labels, "pub fn puzzle2d_handle_kind_label", "fn puzzle2d_handle_display_label")
    host_catalogs = section(host_sync, "fn puzzle2d_host_catalogs_json", "/// 🧱️ The expensive")
    rule_plan = section(receiver, "    fn next_owned_handle_kind", "    fn plan_turn").replace("crate::standards::v1::subsets::any::schema::mutations::", "").replace("crate::standards::v1::subsets::any::schema::records::Puzzle2dKindCompatibility", "Row").replace("crate::standards::v1::subsets::any::schema::records::Puzzle2dCatalogHandleKind", "receiver_records::Puzzle2dCatalogHandleKind")
    identity = section(records, "type KindKeyText", "pub const PUZZLE_2D_SCHEMA")
    key = section(diff, "/// 🔑️ Identifies an authored catalog rule", "/// 🩹 Sparse per-field patch over one `Puzzle2dHandle`")
    key = key.replace(", semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned", "")
    key += section(retained_diff, "impl RetainedKeyBytes for Puzzle2dKindCompatibilityKey", "type List<R>")
    protocol = "#[derive(Default)]\n" + section(key_protocol, "pub struct RetainedKeyByteCursor", "#[derive(Default)]\nstruct KeyComparison")
    rust.write_text(shim.replace("__HOST_CATALOGS__", host_catalogs).replace("__HANDLE_LABEL__", handle_label).replace("__CATALOG_UPSERT__", catalog_upsert).replace("__DIFF_KEY__", key).replace("__KEY_PROTOCOL__", protocol).replace("__RULE_IDENTITY__", identity).replace("__RULE_PLAN__", rule_plan).replace("__RULE_RECORD__", rule_record).replace("__PROD__", str(production)).replace("__SERIALIZER__", str(serializer)).replace("__RECEIVER__", live_receiver).replace("__VALIDATORS__", validators).replace("__FILE_DECODER__", limits + fields + decoder))
    probe = work / "probe"
    subprocess.run([*args, str(rust), "-o", str(probe)], check=True)
    def run(fixture):
        source = work / "case.json"
        source.write_text(json.dumps(fixture))
        return json.loads(subprocess.check_output([probe, source], text=True))

    actual = run(case)
    explicit = deepcopy(case)
    explicit["snapshot"]["meta"]["kindCatalogs"]["nodes"][1]["handles"].append({"id": "α", "handleKind": "import.port", "angle": 2})
    with_templates = run(explicit)
    neutral = json.loads((root / "✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json").read_text())
    presentation = neutral["blockPresentation"]
    explicit["snapshot"]["meta"]["kindCatalogs"]["nodes"][1]["presentation"] = presentation
    explicit["blockPresentation"] = presentation
    explicit["catalogTransfer"] = neutral["catalogTransfer"]
    explicit["catalogMetadata"] = neutral["catalogMetadata"]
    explicit["compatibilityIdentity"] = neutral["compatibilityIdentity"]
    explicit["catalogOwnership"] = neutral["catalogOwnership"]
    with_geometry = run(explicit)
    scratch = deepcopy(case)
    del scratch["snapshot"]["meta"]["manifestId"]
    authored_only = run(scratch)
    del scratch["snapshot"]["meta"]["kindCatalogs"]
    inferred_only = run(scratch)
    scratch["snapshot"]["nodes"].reverse()
    reversed_inference = run(scratch)

manifest, authored = case["manifest"], case["snapshot"]["meta"]["kindCatalogs"]

def ids(rows):
    return [row["id"] for row in rows]

def overlay_ids(base, extras):
    return list(dict.fromkeys([*ids(base), *ids(extras)]))

for key, document_key, base in [
    ("nodeKinds", "nodes", manifest["nodeKinds"]),
    ("handleKinds", "handles", [row for row in manifest["portKinds"] if "color" in row.get("presentation", {})]),
    ("wireKinds", "wires", manifest["wireKinds"]),
    ("edgeKinds", "edges", manifest["edgeKinds"]),
]:
    assert ids(actual["catalog"][key]) == overlay_ids(base, authored[document_key]), (key, actual["catalog"])
assert actual["catalog"]["nodeKinds"][1]["name"] == "Authored shared"
assert ids(actual["picker"]) == overlay_ids(manifest["nodeKinds"], authored["nodes"])
assert actual["picker"][1]["label"] == "Edited shared"
assert ids(actual["derived"]["nodeKinds"]) == ["base", "shared", "new.α", "implicit"]
assert actual["derived"]["nodeKinds"][0]["color"] == "#121212"
assert actual["derived"]["nodeKinds"][0]["handles"] == [{"handleKind":"port", "angle":0.5, "radius":27}]
assert actual["derived"]["nodeKinds"][3]["handles"] == [{"handleKind":"port", "angle":1}]
assert with_templates["catalog"] == with_templates["derived"]
assert with_templates["derived"]["nodeKinds"][2]["handles"] == [{"handleKind":"import.port", "angle":2}]
assert ids(authored_only["catalog"]["nodeKinds"]) == ["shared", "new.α"]
assert ids(authored_only["derived"]["nodeKinds"]) == ["shared", "new.α", "base", "implicit"]
assert inferred_only["catalog"] is None
assert ids(inferred_only["derived"]["nodeKinds"]) == ["base", "implicit"]
assert ids(reversed_inference["derived"]["nodeKinds"]) == ["implicit", "base"]
projected_style = with_geometry["derived"]["nodeKinds"][2]
for field in ("shape", "radius", "width", "height", "color"):
    assert projected_style[field] == presentation[field]
assert projected_style["icon"] == presentation["iconKind"]
assert with_geometry["picker"][2]["presentation"] == presentation
assert with_geometry["transferred"] == {
    **presentation, "label": "Authored", "description": "Exact", "unit": "",
    "variant": neutral["catalogMetadata"]["variant"],
    "attributes": [{"definition":None, **{key:value for key,value in row.items() if key != "id"}} for row in neutral["catalogMetadata"]["attributes"]],
    "authors": [{"email":None, **row} for row in neutral["catalogMetadata"]["authors"]],
    "handleName": neutral["catalogMetadata"]["handleName"], "handleLabel": "Joint",
    "handle": {"id":"east.α", "angle":-1.25, "radius":31},
}
portable = neutral["catalogTransfer"]
assert json.loads(base64.b64decode(portable["payload"].split(",", 1)[1], validate=True)) == portable["catalog"]
assert with_geometry["portability"] == {
    "id": portable["definitionId"], "width": portable["width"], "height": portable["height"], "handleId": portable["handleId"],
}
print("Puzzle2D live and file catalogs, picker, inferred handles, authored presentation, file limits and per-catalog rule and handle ownership match the independent Python oracle.")

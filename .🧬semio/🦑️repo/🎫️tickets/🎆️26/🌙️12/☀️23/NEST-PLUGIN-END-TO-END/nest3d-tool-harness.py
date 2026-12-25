"""Runs the nest3d mapping, solve, session and preview tests against the real engine without any framework crate:
the real sources are compiled with serde derives, the mutations are a small model of the real ones. It proves the
run logic, not the framework wiring (job, service). Run under the engine lock."""
import os, pathlib, re, subprocess, sys, tempfile

root = pathlib.Path(__file__).resolve()
while not (root / "AGENTS.md").exists():
    root = root.parent
nest = root / "✏️s/🔌️plugins/🪺️nest"
art = nest / "🗿️artifacts/🧊️3d"
subset = art / "🏅️standards/🔖️1/🪆️subsets/✳️any"
tool = subset / "✏️editor/🎭️modes/✏️edit/🛠️tools/🪺️nest"
work = pathlib.Path(tempfile.gettempdir()) / "nest3d-tool-harness"


def write(relative, text):
    path = work / relative
    path.parent.mkdir(parents=True, exist_ok=True)
    if not path.exists() or path.read_text() != text:
        path.write_text(text)
    return path


def strip(source):
    source = re.sub(r"^\s*(#\[(canonical_json|state|artifact_schema|child)[^\n]*\]|use (::)?(semio_framework_schema|semio_framework_value_derive|semio_s_artifact_stdio_semio_mesh|store)::[^\n]*)\n", "", source, flags=re.M)
    source = re.sub(r", ToValue, FromValue[^)\]]*(?=\)\])", ", serde::Serialize, serde::Deserialize", source)
    return source.replace("#[value(", "#[serde(")


def source(path, relative):
    text = strip(path.read_text()).replace('#[path = "🧪️tests/🔬️unit/🦀️.rs"]', f'#[path = "{path.parent}/🧪️tests/🔬️unit/🦀️.rs"]')
    return write(relative, text)


def crate(name, body, dependencies=""):
    write(f"{name}/Cargo.toml", f'[package]\nname = "{name.replace("_", "-")}"\nversion = "0.0.0"\nedition = "2021"\n[lib]\npath = "lib.rs"\n[dependencies]\nserde = {{ version = "1", features = ["derive"] }}\nserde_json = "1"\n{dependencies}')
    write(f"{name}/lib.rs", body)


crate("semio_framework_pack_json", "pub enum JsonMemberPolicy { Reject }\npub fn from_json_str<T: serde::de::DeserializeOwned>(text: &str, _policy: JsonMemberPolicy) -> Result<T, serde_json::Error> { serde_json::from_str(text) }\npub fn to_json_string<T: serde::Serialize>(value: &T) -> String { serde_json::to_string(value).expect(\"serialises\") }\n")
crate("semio_framework_value", "pub trait FromValue: serde::de::DeserializeOwned {}\nimpl<T: serde::de::DeserializeOwned> FromValue for T {}\n")

snapshot = (subset / "🧬️schema/📸️snapshot/🦀️.rs").read_text().split("macro_rules! mesh_child_field")[0]
child = "#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]\npub struct ArtifactChild<S> {\n    #[serde(rename = \"childId\")]\n    pub child_id: String,\n    pub target: serde_json::Value,\n    #[serde(skip)]\n    pub marker: std::marker::PhantomData<S>,\n}\n#[derive(Clone, Debug, PartialEq)]\npub struct SemioMeshSnapshot;\n"
write("semio_s_artifact_nest_3d_schema/snapshot.rs", strip(snapshot) + child)

leaves = {"create_part": ("CreatePart", "part", "Part3d"), "move_placements": ("MovePlacements", "placements", "Vec<Placement3d>"), "set_placements": ("SetPlacements", "placements", "Vec<Placement3d>"), "pin_placements": ("PinPlacements", "keys", "Vec<PlacementKey>"), "unpin_placements": ("UnpinPlacements", "keys", "Vec<PlacementKey>"), "unplace_placements": ("UnplacePlacements", "keys", "Vec<PlacementKey>")}
modules = "".join(f"pub mod {module} {{\n    #[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]\n    pub struct {name} {{\n        pub {field}: {kind.replace('P', 'crate::schema::snapshot::P', 1)},\n    }}\n}}\n" for module, (name, field, kind) in leaves.items())
variants = "".join(f"    {name}({module}::{name}),\n" for module, (name, _, _) in leaves.items())
mutations = f'''use crate::schema::snapshot::*;
{modules}pub mod delete_part {{
    #[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
    pub struct DeletePart {{
        pub id: String,
    }}
}}
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "mutation", rename_all = "camelCase")]
pub enum Nest3dMutation {{
{variants}    DeletePart(delete_part::DeletePart),
}}
''' + '''
fn upsert(rows: &mut Vec<Placement3d>, row: Placement3d) {
    match rows.binary_search_by(|other| other.placement_key().cmp(&row.placement_key())) {
        Ok(index) => rows[index] = row,
        Err(index) => rows.insert(index, row),
    }
}

pub fn apply(document: &Nest3dSnapshot, mutation: &Nest3dMutation) -> Nest3dSnapshot {
    let mut next = document.clone();
    match mutation {
        Nest3dMutation::CreatePart(leaf) => next.parts.push(leaf.part.clone()),
        Nest3dMutation::DeletePart(leaf) => next.parts.retain(|part| part.id != leaf.id),
        Nest3dMutation::MovePlacements(leaf) => leaf.placements.iter().for_each(|row| upsert(&mut next.placements, row.clone())),
        Nest3dMutation::SetPlacements(leaf) => next.placements = leaf.placements.clone(),
        Nest3dMutation::PinPlacements(leaf) => next.placements.iter_mut().filter(|row| leaf.keys.contains(&row.placement_key())).for_each(|row| row.pinned = true),
        Nest3dMutation::UnpinPlacements(leaf) => next.placements.iter_mut().filter(|row| leaf.keys.contains(&row.placement_key())).for_each(|row| row.pinned = false),
        Nest3dMutation::UnplacePlacements(leaf) => next.placements.retain(|row| !leaf.keys.contains(&row.placement_key())),
    }
    next.canonicalize();
    next
}

pub fn inverse_nest3d_mutation(document: &Nest3dSnapshot, mutation: &Nest3dMutation) -> Result<Vec<Nest3dMutation>, String> {
    Ok(match mutation {
        Nest3dMutation::SetPlacements(_) => vec![Nest3dMutation::SetPlacements(set_placements::SetPlacements { placements: document.placements.clone() })],
        Nest3dMutation::PinPlacements(leaf) => vec![Nest3dMutation::UnpinPlacements(unpin_placements::UnpinPlacements { keys: leaf.keys.clone() })],
        Nest3dMutation::UnpinPlacements(leaf) => vec![Nest3dMutation::PinPlacements(pin_placements::PinPlacements { keys: leaf.keys.clone() })],
        Nest3dMutation::UnplacePlacements(leaf) => vec![Nest3dMutation::MovePlacements(move_placements::MovePlacements { placements: document.placements.iter().filter(|row| leaf.keys.contains(&row.placement_key())).cloned().collect() })],
        Nest3dMutation::MovePlacements(leaf) => {
            let keys: Vec<PlacementKey> = leaf.placements.iter().map(Placement3d::placement_key).collect();
            let old: Vec<Placement3d> = document.placements.iter().filter(|row| keys.contains(&row.placement_key())).cloned().collect();
            let fresh: Vec<PlacementKey> = keys.into_iter().filter(|key| !old.iter().any(|row| row.placement_key() == *key)).collect();
            let mut steps = Vec::new();
            if !old.is_empty() {
                steps.push(Nest3dMutation::MovePlacements(move_placements::MovePlacements { placements: old }));
            }
            if !fresh.is_empty() {
                steps.push(Nest3dMutation::UnplacePlacements(unplace_placements::UnplacePlacements { keys: fresh }));
            }
            steps
        }
        _ => return Err("not modelled".to_string()),
    })
}
'''
write("semio_s_artifact_nest_3d_schema/mutations.rs", mutations)
crate("semio_s_artifact_nest_3d_schema", f'#![allow(dead_code, unused_imports)]\npub mod schema {{\n    #[path = "{work}/semio_s_artifact_nest_3d_schema/snapshot.rs"]\n    pub mod snapshot;\n    #[path = "{work}/semio_s_artifact_nest_3d_schema/mutations.rs"]\n    pub mod mutations;\n}}\n')

problem = source(art / "🔨️modules/🧮️problem/🦀️.rs", "src/problem.rs")
solve = source(art / "🔨️modules/🏠️host/🧮️solve/🦀️.rs", "src/solve.rs")
session = source(tool / "🧠️session/🦀️.rs", "src/session.rs")
view = source(tool / "👁️view/🦀️.rs", "src/view.rs")

tests = (tool / "🧪️tests/🔬️unit/🦀️.rs").read_text()
tests = re.sub(r"^use semio_os_kernel::[^\n]*\n", "", tests, flags=re.M)
tests, replaced = re.subn(r"    let outcome = mutation\.diff\(document\);\n[^\n]*\n", "    semio_s_artifact_nest_3d_schema::schema::mutations::apply(document, mutation)\n", tests)
assert replaced == 1
tests = tests.replace('include_str!("../🧫️fixtures/', f'include_str!("{tool}/🧪️tests/🧫️fixtures/')
write("src/session_tests.rs", tests)

write("src/lib.rs", f'''#![allow(dead_code, unused_imports)]
#[path = "{problem}"]
pub mod problem;
pub mod host {{
    #[path = "{solve}"]
    pub mod solve;
}}
pub mod tool {{
    #[path = "{session}"]
    pub mod session;
    #[path = "{view}"]
    pub mod view;
    pub const TICK_PAYLOAD_SCHEMA: &str = include_str!("{tool}/🧬️schema/🔣️.json");
    #[cfg(test)]
    #[path = "{work}/src/session_tests.rs"]
    mod tests;
}}
''')

write("Cargo.toml", f'''[workspace]
members = ["semio_framework_pack_json", "semio_framework_value", "semio_s_artifact_nest_3d_schema"]

[package]
name = "nest3d-tool-harness"
version = "0.0.0"
edition = "2021"

[dependencies]
semio-s-plugin-nest-spatial = {{ path = "{nest}/⚙️engine/🧊️spatial/📦️packages/🦀️rust" }}
semio-framework-pack-json = {{ path = "semio_framework_pack_json" }}
semio-framework-value = {{ path = "semio_framework_value" }}
semio-s-artifact-nest-3d-schema = {{ path = "semio_s_artifact_nest_3d_schema" }}
serde = {{ version = "1", features = ["derive"] }}
serde_json = "1"

[profile.test]
opt-level = 2
''')

toolchain = re.search(r'channel = "([^"]+)"', (root / "rust-toolchain.toml").read_text()).group(1)
environment = dict(os.environ, RUSTUP_TOOLCHAIN=toolchain)
sys.exit(subprocess.run(["cargo", "test", "-j", "2", "--manifest-path", str(work / "Cargo.toml"), "--lib", *sys.argv[1:]], cwd=work, env=environment).returncode)

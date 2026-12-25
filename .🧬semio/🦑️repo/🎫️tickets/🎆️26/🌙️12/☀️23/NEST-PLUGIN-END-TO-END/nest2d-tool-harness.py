"""Runs the nest session, conversion and solve tests against the real engine without any framework crate:
the real snapshot, inference and session sources are compiled with serde derives, the mutations are a small
model of the real ones. It proves the run logic, not the framework wiring. Run under the engine lock."""
import os, pathlib, re, subprocess, sys, tempfile

root = pathlib.Path(__file__).resolve()
while not (root / "AGENTS.md").exists():
    root = root.parent
nest = root / "✏️s/🔌️plugins/🪺️nest"
subset = nest / "🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any"
tool = subset / "✏️editor/🎭️modes/✏️edit/🛠️tools/🪺️nest"
work = pathlib.Path(tempfile.gettempdir()) / "nest2d-tool-harness"


def write(relative, text):
    path = work / relative
    path.parent.mkdir(parents=True, exist_ok=True)
    if not path.exists() or path.read_text() != text:
        path.write_text(text)
    return path


def strip(source):
    source = re.sub(r"^\s*(#\[(canonical_json|state|artifact_schema)[^\n]*\]|use (::)?(semio_framework|semio_framework_schema|semio_framework_value_derive)[^\n]*)\n", "", source, flags=re.M)
    source = re.sub(r", ToValue, FromValue[^)\]]*(?=\)\])", ", serde::Serialize, serde::Deserialize", source)
    return source.replace("#[value(", "#[serde(")


snapshot = (subset / "🧬️schema/📸️snapshot/🦀️.rs").read_text()
snapshot = snapshot.split("//#region 🔑️Keys")[0] + "impl std::fmt::Display" + snapshot.split("impl std::fmt::Display")[1]
snapshot = strip(snapshot).replace('#[path = "🧾️validation/🦀️.rs"]', f'#[path = "{subset}/🧬️schema/📸️snapshot/🧾️validation/🦀️.rs"]')
write("src/snapshot.rs", snapshot)
inferences = strip((subset / "🧬️schema/💡️inferences/🦀️.rs").read_text())
write("src/inferences.rs", inferences)

write("src/lib.rs", f'''#![allow(dead_code, unused_imports)]
pub mod schema {{
    #[path = "{work}/src/snapshot.rs"]
    pub mod snapshot;
}}
pub mod standards {{
    pub mod v1 {{
        pub mod subsets {{
            pub mod any {{
                pub mod schema {{
                    #[path = "{work}/src"]
                    pub mod inferences {{
                        #[path = "inferences.rs"]
                        mod types;
                        pub use types::*;
                        #[path = "{subset}/🧬️schema/💡️inferences/🔄️conversion/🦀️.rs"]
                        pub mod conversion;
                        #[path = "{subset}/🧬️schema/💡️inferences/🧮️solve/🦀️.rs"]
                        pub mod solve;
                    }}
                }}
            }}
        }}
    }}
}}
pub use standards::v1::subsets::any::schema::inferences;
pub mod mutations;
#[path = "{tool}/🧠️session/🦀️.rs"]
pub mod session;
#[cfg(test)]
#[path = "{tool}/🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
''')

write("src/mutations.rs", '''use crate::schema::snapshot::*;

macro_rules! leaf {
    ($module:ident, $name:ident, $field:ident, $type:ty) => {
        pub mod $module {
            #[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
            pub struct $name {
                pub $field: $type,
            }
        }
    };
}
leaf!(create_part, CreatePart, part, crate::schema::snapshot::Nest2dPart);
leaf!(delete_part, DeletePart, id, String);
leaf!(move_placements, MovePlacements, placements, Vec<crate::schema::snapshot::Nest2dPlacement>);
leaf!(set_placements, SetPlacements, placements, Vec<crate::schema::snapshot::Nest2dPlacement>);
leaf!(pin_placements, PinPlacements, keys, Vec<crate::schema::snapshot::Nest2dInstanceKey>);
leaf!(unpin_placements, UnpinPlacements, keys, Vec<crate::schema::snapshot::Nest2dInstanceKey>);
leaf!(unplace_placements, UnplacePlacements, keys, Vec<crate::schema::snapshot::Nest2dInstanceKey>);

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Nest2dMutation {
    CreatePart(create_part::CreatePart),
    DeletePart(delete_part::DeletePart),
    MovePlacements(move_placements::MovePlacements),
    SetPlacements(set_placements::SetPlacements),
    PinPlacements(pin_placements::PinPlacements),
    UnpinPlacements(unpin_placements::UnpinPlacements),
    UnplacePlacements(unplace_placements::UnplacePlacements),
}

fn upsert(rows: &mut Vec<Nest2dPlacement>, row: Nest2dPlacement) {
    match rows.binary_search_by(|other| other.key().cmp(&row.key())) {
        Ok(index) => rows[index] = row,
        Err(index) => rows.insert(index, row),
    }
}

pub fn apply(document: &Nest2dSnapshot, mutation: &Nest2dMutation) -> Nest2dSnapshot {
    let mut next = document.clone();
    match mutation {
        Nest2dMutation::CreatePart(leaf) => {
            let index = next.parts.partition_point(|part| part.id < leaf.part.id);
            next.parts.insert(index, leaf.part.clone());
        }
        Nest2dMutation::DeletePart(leaf) => {
            next.parts.retain(|part| part.id != leaf.id);
            next.placements.retain(|row| row.part_id != leaf.id);
        }
        Nest2dMutation::MovePlacements(leaf) => leaf.placements.iter().for_each(|row| upsert(&mut next.placements, row.clone())),
        Nest2dMutation::SetPlacements(leaf) => next.placements = leaf.placements.clone(),
        Nest2dMutation::PinPlacements(leaf) => next.placements.iter_mut().filter(|row| leaf.keys.contains(&row.key())).for_each(|row| row.pinned = true),
        Nest2dMutation::UnpinPlacements(leaf) => next.placements.iter_mut().filter(|row| leaf.keys.contains(&row.key())).for_each(|row| row.pinned = false),
        Nest2dMutation::UnplacePlacements(leaf) => next.placements.retain(|row| !leaf.keys.contains(&row.key())),
    }
    next
}

pub fn inverse_nest2d_mutation(document: &Nest2dSnapshot, mutation: &Nest2dMutation) -> Result<Vec<Nest2dMutation>, String> {
    let rows = |keys: &[Nest2dInstanceKey]| document.placements.iter().filter(|row| keys.contains(&row.key())).cloned().collect::<Vec<_>>();
    Ok(match mutation {
        Nest2dMutation::CreatePart(leaf) => vec![Nest2dMutation::DeletePart(delete_part::DeletePart { id: leaf.part.id.clone() })],
        Nest2dMutation::DeletePart(leaf) => {
            let part = document.parts.iter().find(|part| part.id == leaf.id).ok_or("part")?.clone();
            let placements = document.placements.iter().filter(|row| row.part_id == leaf.id).cloned().collect();
            vec![Nest2dMutation::CreatePart(create_part::CreatePart { part }), Nest2dMutation::MovePlacements(move_placements::MovePlacements { placements })]
        }
        Nest2dMutation::SetPlacements(_) => vec![Nest2dMutation::SetPlacements(set_placements::SetPlacements { placements: document.placements.clone() })],
        Nest2dMutation::PinPlacements(leaf) => vec![Nest2dMutation::UnpinPlacements(unpin_placements::UnpinPlacements { keys: leaf.keys.clone() })],
        Nest2dMutation::UnpinPlacements(leaf) => vec![Nest2dMutation::PinPlacements(pin_placements::PinPlacements { keys: leaf.keys.clone() })],
        Nest2dMutation::UnplacePlacements(leaf) => vec![Nest2dMutation::MovePlacements(move_placements::MovePlacements { placements: rows(&leaf.keys) })],
        Nest2dMutation::MovePlacements(leaf) => {
            let keys: Vec<Nest2dInstanceKey> = leaf.placements.iter().map(Nest2dPlacement::key).collect();
            let old = rows(&keys);
            let fresh: Vec<Nest2dInstanceKey> = keys.into_iter().filter(|key| !old.iter().any(|row| row.key() == *key)).collect();
            let mut steps = Vec::new();
            if !old.is_empty() {
                steps.push(Nest2dMutation::MovePlacements(move_placements::MovePlacements { placements: old }));
            }
            if !fresh.is_empty() {
                steps.push(Nest2dMutation::UnplacePlacements(unplace_placements::UnplacePlacements { keys: fresh }));
            }
            steps
        }
    })
}
''')

write("semio_framework_pack_json/Cargo.toml", '[package]\nname = "semio-framework-pack-json"\nversion = "0.0.0"\nedition = "2021"\n[lib]\npath = "lib.rs"\n[dependencies]\nserde = "1"\nserde_json = "1"\n')
write("semio_framework_pack_json/lib.rs", "pub enum JsonMemberPolicy { Reject }\npub fn from_json_str<T: serde::de::DeserializeOwned>(text: &str, _policy: JsonMemberPolicy) -> Result<T, serde_json::Error> { serde_json::from_str(text) }\n")
write("semio_framework_value/Cargo.toml", '[package]\nname = "semio-framework-value"\nversion = "0.0.0"\nedition = "2021"\n[lib]\npath = "lib.rs"\n[dependencies]\nserde = "1"\n')
write("semio_framework_value/lib.rs", "pub trait FromValue: serde::de::DeserializeOwned {}\nimpl<T: serde::de::DeserializeOwned> FromValue for T {}\n")

tests = (tool / "🧪️tests/🔬️unit/🦀️.rs").read_text()
kernel = "semio_os_kernel::apply_mutation(document, mutation).map(|(state, _)| state).expect(\"mutation applies\")"
assert kernel in tests
write("src/session_tests.rs", tests.replace(kernel, "crate::mutations::apply(document, mutation)").replace('include_str!("../🧫️fixtures/', f'include_str!("{tool}/🧪️tests/🧫️fixtures/'))
library = (work / "src/lib.rs").read_text().replace(f"{tool}/🧪️tests/🔬️unit/🦀️.rs", f"{work}/src/session_tests.rs")
write("src/lib.rs", library)

write("Cargo.toml", f'''[workspace]
members = ["semio_framework_pack_json", "semio_framework_value"]

[package]
name = "nest2d-tool-harness"
version = "0.0.0"
edition = "2021"

[dependencies]
semio-s-plugin-nest-engine = {{ path = "{nest}/⚙️engine/📦️packages/🦀️rust" }}
semio-framework-pack-json = {{ path = "semio_framework_pack_json" }}
semio-framework-value = {{ path = "semio_framework_value" }}
serde = {{ version = "1", features = ["derive"] }}
serde_json = "1"

[profile.test]
opt-level = 2
''')

toolchain = re.search(r'channel = "([^"]+)"', (root / "rust-toolchain.toml").read_text()).group(1)
environment = dict(os.environ, RUSTUP_TOOLCHAIN=toolchain)
sys.exit(subprocess.run(["cargo", "test", "-j", "2", "--manifest-path", str(work / "Cargo.toml"), "--lib", *sys.argv[1:]], cwd=work, env=environment).returncode)

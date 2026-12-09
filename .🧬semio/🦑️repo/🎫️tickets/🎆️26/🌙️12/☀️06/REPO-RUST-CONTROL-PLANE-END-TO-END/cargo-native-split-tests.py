import os, re
ROOT = "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native"
os.chdir(ROOT)
src = open("/private/tmp/claude-501/s/488466868768/scratchpad/native-before/🧪️tests/🦀️.rs").read().split("\n")
def lines(a, b): return "\n".join(src[a - 1:b])
def anchor(text): return re.sub(r'disk\("\.\./', 'disk("', text)

disk_fn = 'fn native() -> std::path::PathBuf { std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..") }\nfn disk(relative: &str) -> String { std::fs::read_to_string(native().join(relative)).expect("fixture file") }'
json_fn = 'fn json(text: &str) -> Value { serde_json::from_str(text).expect("fixture") }'
list_fn = 'fn list<T: serde::de::DeserializeOwned>(value: &Value) -> Vec<T> { serde_json::from_value(value.clone()).expect("fixture list") }'
def scratch_fn(prefix):
    return f'''fn scratch(name: &str) -> PathBuf {{
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_nanos());
    let path = std::env::temp_dir().join(format!("{prefix}-{{name}}-{{}}-{{nanos}}", std::process::id()));
    std::fs::create_dir_all(&path).unwrap();
    path
}}'''

# ---------- broker
broker = f'''//! 🧪 Proves the memory broker against the vectors of the TypeScript admission module it replaces and against its own socket protocol.
//! @see ../🧬️schema/🔣️.json

use crate as broker;
use crate::{{Observation, Running, State, Waiter}};
use serde_json::Value;
use std::path::PathBuf;

static ADMISSION: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| disk("../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/🧫️fixtures/🔣️.json"));
static AVAILABLE: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| disk("../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/🧯️available/🔣️.json"));

{disk_fn}
{json_fn}
{list_fn}
{scratch_fn("semio-broker-test")}

fn same(left: f64, right: f64) -> bool {{ (left - right).abs() <= right.abs() * 1e-12 + 1e-9 }}

'''
broker += anchor(lines(30, 122)).replace('disk("', 'disk("') + "\n\n"
broker += lines(259, 330) + "\n\n"
broker += lines(374, 395) + "\n\n"
broker += '''#[test]
fn the_embedded_admission_subset_equals_the_full_schema() {
    let native = json(&std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../🧬️schema/🔣️.json")).expect("broker schema"));
    let admission = json(&disk("../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧬️schema/🔣️.json"));
    let covered = |subset: &Value, full: &Value| subset.as_object().unwrap().iter().all(|(key, value)| full.get(key).is_some_and(|other| match (value, other) { (Value::Object(_), Value::Object(_)) => value.as_object().unwrap().iter().all(|(inner, part)| other.get(inner) == Some(part)), _ => value == other }));
    assert!(covered(&native["definitions"]["Admission"]["const"], &admission["definitions"]["Policy"]["const"]));
}

'''
unit = lines(407, 417).replace('disk("../../../../../../../../', 'disk("../../../../../../../')
broker += unit + "\n"
open("🛰️broker/🧪️tests/🦀️.rs", "w").write(broker)

# the subsets test body to copy the covered closure exactly from the original
orig_covered = [l for l in src if l.strip().startswith("let covered =")][0]
text = open("🛰️broker/🧪️tests/🦀️.rs").read()
new_covered = [l for l in text.split("\n") if l.strip().startswith("let covered =")][0]
text = text.replace(new_covered, orig_covered)
open("🛰️broker/🧪️tests/🦀️.rs", "w").write(text)

# ---------- lanes pool tests
pool = f'''//! 🧪 Proves the lane pool laws against the vectors of the unit cache pool model and the real lane directories, volumes and sizes of the platform.
//! @see ../../🧬️schema/🔣️.json

use crate as lanes;
use crate::{{Acquire, Choice, PoolBounds, PoolLane, Request}};
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::PathBuf;

static POOL: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| disk("../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧪️tests/🏊️pool-model/🔣️.json"));
static POOL_ADMISSION: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| disk("../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧪️tests/🚦️admission/🔣️.json"));
static FLAVOUR: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| disk("../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧪️tests/🌡️flavour-need/🔣️.json"));
static RESTART: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| disk("../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧪️tests/⏳️restart-hold/🔣️.json"));
static RETENTION: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| disk("../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧪️tests/🛡️product-retention/🔣️.json"));

{disk_fn}
{json_fn}
{list_fn}
{scratch_fn("semio-lanes-test")}

'''
pool += lines(124, 223) + "\n\n" + lines(343, 370) + "\n\n"
pool += '''#[test]
fn the_embedded_unit_cache_subset_equals_the_full_schema() {
    let native = json(&std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../🧬️schema/🔣️.json")).expect("lanes schema"));
    let unit = json(&disk("../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧬️schema/🔣️.json"));
''' + orig_covered + '''
    assert!(covered(&native["definitions"]["UnitCache"]["const"], &unit["definitions"]["Policy"]["const"]));
}
'''
os.makedirs("🛤️lanes/🧪️tests/🏊️pool", exist_ok=True)
open("🛤️lanes/🧪️tests/🏊️pool/🦀️.rs", "w").write(pool)

# ---------- core tests
core = f'''//! 🧪 Proves the phase ledger, the job token pool and the command helpers of the native Cargo session against the TypeScript vectors and against the `jobserver` crate, the third-party implementation of the same protocol.
//! @see ../🧬️schema/🔣️.json

use crate::{{jobserver::Jobserver, ledger}};
use serde_json::Value;
use std::path::PathBuf;

static REQUESTS: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| disk("../🪪️request/🧪️tests/🔣️.json"));

fn disk(relative: &str) -> String {{ std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(relative)).expect("fixture file") }}
{json_fn}
{list_fn}
{scratch_fn("semio-native-test")}

'''
core += lines(225, 257) + "\n\n" + lines(331, 341) + "\n"
open("🧪️tests/🦀️.rs", "w").write(core)
print("ok")

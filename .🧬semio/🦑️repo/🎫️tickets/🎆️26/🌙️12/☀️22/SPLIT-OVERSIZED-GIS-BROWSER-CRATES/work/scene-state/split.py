"""Stages the pending-raster split of semio-renderer-wgpu-scene-state below the ticket's tree."""
import hashlib, json, os, re

W = os.environ["W"]
E = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine"
G = E + "/🎯️targets/🧊️wgpu"
OLD = G + "/🎭️scene-state"
NEW = G + "/🪣️pending-raster"
MODULE = E + "/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🪣️pending-raster/🦀️.rs"
FIXTURES = G + "/🏗️compiler/🌐️wasm/🧪️tests/🧫️fixtures"
bases = []

def load(path):
    data = open(path, "rb").read()
    bases.append(f"{hashlib.sha256(data).hexdigest()}  {path}")
    return data.decode()

def stage(path, text, new=False):
    if new:
        bases.append(f"new  {path}")
    target = os.path.join(W, "tree", path)
    os.makedirs(os.path.dirname(target), exist_ok=True)
    open(target, "w", newline="").write(text)

def swap(text, old, new, count=1):
    assert text.count(old) == count, (old, text.count(old))
    return text.replace(old, new)

def drop_lines(text, pattern, count):
    kept = [line for line in text.split("\n") if not re.search(pattern, line)]
    assert len(text.split("\n")) - len(kept) == count, (pattern, len(text.split("\n")) - len(kept))
    return "\n".join(kept)

module = load(MODULE)
module = swap(module, "pub(crate) fn new_boxed(", "pub fn new_boxed(")
module = swap(module, "pub(crate) fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {", "pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {")
module = swap(module, "pub(crate) fn terminal_is_empty(&self)", "pub fn terminal_is_empty(&self)")
stage(MODULE, module)

root = load(OLD + "/🦀️.rs")
cell = root[root.index("/// 🧵️ Native scene state shared"):root.index("#[cfg(target_arch = \"wasm32\")]\nthread_local!")]
cell = swap(cell, "    const fn new() -> Self {", "    pub const fn new() -> Self {")
cell = swap(cell, "#[cfg(not(target_arch = \"wasm32\"))]\nimpl<T: Default + 'static> SceneCell<T> {", "#[cfg(not(target_arch = \"wasm32\"))]\nimpl<T> Default for SceneCell<T> {\n    fn default() -> Self {\n        Self::new()\n    }\n}\n\n#[cfg(not(target_arch = \"wasm32\"))]\nimpl<T: Default + 'static> SceneCell<T> {")
locals_ = [line for line in root.split("\n") if line.startswith("    pub static PENDING_RASTER_")]
natives = re.findall(r"#\[cfg\(not\(target_arch = \"wasm32\"\)\)\]\npub static PENDING_RASTER_[^\n]*\n", root)
assert len(locals_) == 6 and len(natives) == 6

new_root = """//! 🧺️ Pending raster: the bounded raster upload registry below the scene state, and the scene cell that holds the scene statics.
//!
//! The upload queues, surfaces, admissions, mounted rows and authority close with their statics, and the native `SceneCell` the scene state shares.

extern crate semio_renderer_wgpu_contracts as element_contracts;
use crate::element_contracts::{AdmittedSurfaceCloseOwner, AdmittedSurfaceEntry, AdmittedSurfaceMap, AdmittedSurfaceToken, RasterUploadRefusal, SCENE_SURFACE_CAPACITY, SCENE_SURFACE_ID_BYTE_CAPACITY};
use semio_ui_prepared::{PreparedRasterProducer, PreparedRasterRejected, PreparedRasterReservation};
use std::cell::RefCell;
#[cfg(not(target_arch = "wasm32"))]
use semio_renderer_wgpu_thread_isolation::{ISOLATED, isolated_cell};
#[cfg(not(target_arch = "wasm32"))]
use std::sync::{Mutex, OnceLock};

""" + cell + """#[cfg(target_arch = "wasm32")]
thread_local! {
""" + "\n".join(locals_) + """
}

""" + "".join(natives) + """
#[path = "../../../🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🪣️pending-raster/🦀️.rs"]
mod pending_raster;
pub use pending_raster::*;
"""
stage(NEW + "/🦀️.rs", new_root, new=True)

root = swap(root, root[root.index("/// 🧵️ Native scene state shared"):root.index("#[cfg(target_arch = \"wasm32\")]\nthread_local!")], "")
root = drop_lines(root, r"^    pub static PENDING_RASTER_", 6)
for block in natives:
    root = swap(root, block, "")
root = swap(root, "#[path = \"../../../🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🪣️pending-raster/🦀️.rs\"]\nmod pending_raster;\npub use pending_raster::*;\n", "pub use semio_renderer_wgpu_pending_raster::*;\n")
root = swap(root, "AdmittedSurfaceCloseOwner, AdmittedSurfaceEntry, AdmittedSurfaceFault, AdmittedSurfaceMap, AdmittedSurfaceRejected, AdmittedSurfaceToken, SCENE_SURFACE_CAPACITY, SCENE_SURFACE_ID_BYTE_CAPACITY}", "AdmittedSurfaceCloseOwner, AdmittedSurfaceFault, AdmittedSurfaceMap, AdmittedSurfaceRejected, SCENE_SURFACE_CAPACITY}")
root = swap(root, "#[cfg(not(target_arch = \"wasm32\"))]\nuse semio_renderer_wgpu_thread_isolation::{ISOLATED, isolated_cell};\n", "")
for name in ["Mutex", "OnceLock"]:
    root = swap(root, f"#[cfg(not(target_arch = \"wasm32\"))]\nuse std::sync::{name};\n", "")
root = drop_lines(root, r"^use crate::element_contracts::RasterUploadRefusal;|^use semio_ui_prepared::PreparedRaster", 4)
root = swap(root, "//! The scene cell and its statics (scene state,", "//! The scene statics (scene state,")
root = swap(root, "//! map, the pending raster registry, the camera dispatch ledger,", "//! map, the camera dispatch ledger,")
root = swap(root, "host and the chrome ledger, and the list,", "host and the chrome ledger, the pending raster registry and scene cell re-exported from below, and the list,")
stage(OLD + "/🦀️.rs", root)

manifest = load(OLD + "/📦️packages/🦀️rust/Cargo.toml")
line = {m.group(1): m.group(0) for m in re.finditer(r"^([\w-]+) = [^\n]*$", manifest.split("[dependencies]")[1].split("[target.")[0], re.M)}
dev = {m.group(1): m.group(0) for m in re.finditer(r"^([\w-]+) = [^\n]*$", manifest.split("[dev-dependencies]")[1], re.M)}
moved = ["semio-renderer-wgpu-contracts", "semio-renderer-wgpu-host-base", "semio-renderer-wgpu-thread-isolation", "semio-framework-job", "semio-renderer-wgpu-raster-decode", "semio-framework-trace", "semio-framework-value", "semio-framework-value-source-turn", "semio-ui-prepared", "semio-ui-wgpu-raster-index"]
new_manifest = f"""[package]
workspace = "../../../../../../../../../../.."
name = "semio-renderer-wgpu-pending-raster"
version = "0.1.0"
edition = "2021"
rust-version.workspace = true
description = "Bounded pending raster upload registry and the scene cell below the scene state"

[package.metadata.semio]
role = "framework"
id = "os-renderer-wgpu-pending-raster"

[package.metadata.semio.rust-source-boundary]
maxSourceBytes = 262144
maxSourceFiles = 32
maxActiveLines = 4000

[lints]
workspace = true

[lib]
path = "../../🦀️.rs"

[features]
testkit = ["semio-framework-job/testkit", "semio-renderer-wgpu-contracts/testkit", "semio-renderer-wgpu-thread-isolation/isolated", "semio-renderer-wgpu-raster-decode/testkit"]

[dependencies]
""" + "\n".join(line[name] for name in moved) + "\n\n[dev-dependencies]\n" + "\n".join(dev[name] for name in ["semio-renderer-wgpu-raster-decode", "semio-framework-job", "semio-ui-prepared"]) + "\n" + line["semio-framework-value"].replace(" }", ', features = ["testkit"] }') + "\n"
stage(NEW + "/📦️packages/🦀️rust/Cargo.toml", new_manifest, new=True)

project = json.load(open(OLD + "/📦️packages/🦀️rust/📋️project.json"))
project["name"] = "@semio-tech/os-renderer-wgpu-pending-raster-rs"
stage(NEW + "/📦️packages/🦀️rust/📋️project.json", json.dumps(project, indent=2, ensure_ascii=False) + "\n", new=True)

for name in ["semio-renderer-wgpu-thread-isolation", "semio-renderer-wgpu-raster-decode", "semio-framework-value-source-turn", "semio-ui-prepared", "semio-ui-wgpu-raster-index"]:
    manifest = swap(manifest, line[name] + "\n", "")
dependency = 'semio-renderer-wgpu-pending-raster = { path = "../../../🪣️pending-raster/📦️packages/🦀️rust" }'
manifest = swap(manifest, line["semio-renderer-wgpu-host-base"] + "\n", line["semio-renderer-wgpu-host-base"] + "\n" + dependency + "\n")
manifest = swap(manifest, '"semio-renderer-wgpu-thread-isolation/isolated", "semio-renderer-wgpu-raster-decode/testkit"]', '"semio-renderer-wgpu-pending-raster/testkit"]')
for name in ["semio-renderer-wgpu-raster-decode", "semio-ui-prepared"]:
    manifest = swap(manifest, dev[name] + "\n", "")
manifest = swap(manifest, "[dev-dependencies]\n", "[dev-dependencies]\n" + dependency.replace(" }", ', features = ["testkit"] }') + "\n")
manifest = swap(manifest, "Scene state, pending raster, camera dispatch", "Scene state, camera dispatch")
stage(OLD + "/📦️packages/🦀️rust/Cargo.toml", manifest)

cases = load(FIXTURES + "/🔣️.json")
entry = lambda indent: f'{indent}{{\n{indent}  "manifest": "{NEW}/📦️packages/🦀️rust/Cargo.toml",\n{indent}  "name": "semio-renderer-wgpu-pending-raster"\n{indent}}},\n'
anchor = re.search(r'( *)\{\n *"manifest": "[^"\n]*",\n *"name": "semio-renderer-wgpu-program-bridge"', cases)
cases = cases[:anchor.start()] + entry(anchor.group(1)) + cases[anchor.start():]
json.loads(cases)
stage(FIXTURES + "/🔣️.json", cases)
schema = load(FIXTURES + "/schema.json")
schema = swap(schema, '"minItems": 99,', '"minItems": 100,')
schema = swap(schema, '"maxItems": 99,', '"maxItems": 100,')
stage(FIXTURES + "/schema.json", schema)

open(os.path.join(W, "bases.txt"), "w").write("\n".join(bases) + "\n")

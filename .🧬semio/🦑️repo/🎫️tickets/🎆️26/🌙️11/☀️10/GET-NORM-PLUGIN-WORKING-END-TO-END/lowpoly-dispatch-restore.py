from pathlib import Path
import os

root = Path.cwd()
relative = Path("✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor")
editor = root / relative
held = Path("/Users/ueli/.l/3f08/c/298e3db96fb2") / relative / "🦀️.rs"
dispatch = editor / "🎮️commands/🧬️dispatch"
if dispatch.exists():
    raise SystemExit("dispatch path has arrived; preserve it and inspect before proceeding")
original = held.read_text()
start = original.index("semio_plugin::app_commands! {")
end = original.index("//#endregion 🔖️Commands", start)
block = original[start:end]
if not (editor / "🌉️args-bridge/🦀️.rs").is_file():
    raise SystemExit("the authoritative action bridge is absent")
prefix = '''//! 🎯️ The lowpoly editor's typed command dispatch and action bridge.

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;

use semio_plugin::Fault;
use semio_s_artifact_lowpoly_lowpoly_commands::{add_primitive, camera, chrome, engagement, document, media, mesh_edit, object, operation, paint, patch_object, selection, sun, transform, utility, uv};
use semio_s_artifact_lowpoly_lowpoly_config::{LowpolyConfig, LowpolyConfigMutation};
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot;
use semio_s_artifact_lowpoly_lowpoly_mutations::LowpolyMutation;
use semio_s_artifact_lowpoly_lowpoly_view::editor::lowpoly::session::LowpolyScratch;

//#region 🔖️Commands
'''
suffix = '''//#endregion 🔖️Commands

#[path = "../../🌉️args-bridge/🦀️.rs"]
pub mod args_bridge;
'''
manifest = '''[package]
workspace = "../../../../../../../../.."
name = "semio-s-artifact-lowpoly-lowpoly-commands-dispatch"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
description = "Lowpoly editor typed command dispatch"

[package.metadata.semio]
role = "library"

[lints]
workspace = true

[lib]
path = "../../🦀️.rs"

[dependencies]
semio-framework-dsl-record = { workspace = true }
semio-framework-dsl-record-derive = { workspace = true }
semio-framework-pack-json = { workspace = true }
semio-framework-value = { workspace = true }
semio-framework-value-derive = { workspace = true }
semio-os-kernel = { workspace = true }
semio-plugin = { workspace = true }
semio-s-artifact-lowpoly-lowpoly-commands = { workspace = true }
semio-s-artifact-lowpoly-lowpoly-config = { workspace = true }
semio-s-artifact-lowpoly-lowpoly-model = { workspace = true }
semio-s-artifact-lowpoly-lowpoly-mutations = { workspace = true }
semio-s-artifact-lowpoly-lowpoly-view = { workspace = true }
'''
dispatch.mkdir()
package = dispatch / "📦️packages/🦀️rust"
package.mkdir(parents=True)
for path, text in [(dispatch / "🦀️.rs", prefix + block + suffix), (package / "Cargo.toml", manifest)]:
    with path.open("x") as output:
        output.write(text)
print("authentic typed command declaration and existing action bridge wired to the declared dispatch owner")

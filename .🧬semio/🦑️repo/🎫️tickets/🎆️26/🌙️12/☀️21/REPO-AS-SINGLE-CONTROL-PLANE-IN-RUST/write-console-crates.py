"""📦️ Writes the manifests, project files and library roots of the console crate family and registers them in the workspace."""
import json, pathlib, re

ROOT = pathlib.Path.cwd()
MODULES = ROOT / "🧰️framework/🛍️products/🦑️repo/🔨️modules"
DASH = MODULES / "🎛️dashboard"
C = DASH / "🎛️console"
UP = "../../../../../../../../"
M = "../../../../"

def path(rel): return {"path": rel}
def local(folder, package): return f'{{ path = "../../../{folder}/📦️packages/🦀️rust", package = "{package}" }}'
def console(folder, name): return f'{{ path = "../../../{folder}/📦️packages/🦀️rust", package = "semio-framework-repo-dashboard-console-{name}" }}'

DEPENDENCIES = {
    "console_host": console("🖥️host", "host"),
    "console_projects": console("🗂️projects", "projects"),
    "console_fleet": console("📡️fleet", "fleet"),
    "console_kernel": console("🧠️kernel", "kernel"),
    "console_view": console("🪟️view", "view"),
    "dashboard_daemon": '{ path = "../../../../🌀️daemon/📦️packages/🦀️rust", package = "semio-framework-repo-dashboard-daemon" }',
    "dashboard_fleet": '{ path = "../../../../📊️fleet/📦️packages/🦀️rust", package = "semio-framework-repo-dashboard-fleet" }',
    "dashboard_inventory": '{ path = "../../../../📚️inventory/📦️packages/🦀️rust", package = "semio-framework-repo-dashboard-inventory" }',
    "dashboard_wire": '{ path = "../../../../🌀️daemon/🧵️wire/📦️packages/🦀️rust", package = "semio-framework-repo-dashboard-wire" }',
    "machine_state": f'{{ path = "{UP}🔨️modules/🏃️process/🏗️build/🏠️machine-state/📦️packages/🦀️rust", package = "semio-framework-process-machine-state" }}',
    "process_metrics": f'{{ path = "{UP}🔨️modules/🏃️process/🏗️build/📈️metrics/📦️packages/🦀️rust", package = "semio-framework-process-metrics" }}',
    "repo_blockers": '{ path = "../../../../../🚧️blockers/📦️packages/🦀️rust", package = "semio-framework-repo-blockers" }',
    "semio-framework-repo-workspace": '{ path = "../../../../../🏠️workspace/📦️packages/🦀️rust" }',
    "semio-ui-tui-core": f'{{ path = "{UP}🔨️modules/🖱️ui/⌨️tui/🧱️cell-model/📦️packages/🦀️rust" }}',
    "serde_json": "{ workspace = true }",
    "getrandom": '"0.3.4"',
    "ureq": '{ version = "2" }',
    "tokio-rustls": '{ version = "0.26", default-features = false, features = ["logging", "ring", "tls12"] }',
    "rustls-pemfile": '"2"',
}

CRATES = {
    "host": ("🖥️host", "host telemetry, fleet identity and clock of the console", ["dashboard_fleet", "dashboard_wire", "machine_state", "repo_blockers", "serde_json"], {}),
    "projects": ("🗂️projects", "project, build, duration, dependency and freshness projections of the console", ["console_host", "dashboard_daemon", "dashboard_fleet", "machine_state", "process_metrics", "semio-framework-repo-workspace", "serde_json"], {}),
    "fleet": ("📡️fleet", "machine, activity, power, artifact and critical path observations of the fleet for the console", ["console_host", "console_projects", "dashboard_daemon", "dashboard_fleet", "dashboard_wire", "machine_state", "serde_json"], {}),
    "kernel": ("🧠️kernel", "console kernel: event journal, state queries, worker command execution and peer transport", ["console_fleet", "console_host", "console_projects", "dashboard_daemon", "dashboard_fleet", "dashboard_inventory", "dashboard_wire", "machine_state", "repo_blockers", "serde_json", "getrandom", "ureq"], {"axum": '{ version = "0.8", default-features = false }'}),
    "web": ("🌐️web", "web console: authenticated API and embedded page over the console kernel", ["console_kernel", "serde_json", "tokio-rustls", "rustls-pemfile"], {"axum": '{ version = "0.8" }', "tokio": '{ version = "1", default-features = false, features = ["macros", "net", "rt-multi-thread", "signal", "sync", "time"] }'}),
    "view": ("🪟️view", "console view state and its text, sheet and graph projections", ["console_host", "console_projects", "serde_json"], {}),
    "terminal": ("⌨️terminal", "terminal console: full screen workspace and plain screen reader mode", ["console_kernel", "console_view", "semio-ui-tui-core", "serde_json"], {}),
}

for name, (folder, description, needs, extra) in CRATES.items():
    package = C / folder / "📦️packages/🦀️rust"
    package.mkdir(parents=True, exist_ok=True)
    lines = [f"{dependency} = {DEPENDENCIES[dependency]}" for dependency in needs] + [f"{dependency} = {spec}" for dependency, spec in extra.items()]
    text = f'''[package]
workspace = "{UP}../"
name = "semio-framework-repo-dashboard-console-{name}"
version = "0.1.0"
edition = "2021"
rust-version.workspace = true
description = "repo dashboard {description}"

[package.metadata.semio]
role = "tool"
id = "repo-dashboard-console-{name}"

[package.metadata.semio.rust-source-boundary]
maxSourceBytes = 262144
maxSourceFiles = 32
maxActiveLines = 4000

[lints]
workspace = true

[lib]
name = "console_{name}"
path = "../../🦀️.rs"

[dependencies]
''' + "\n".join(lines) + "\n"
    if name == "terminal":
        text += '\n[target.\'cfg(unix)\'.dependencies]\nlibc = "0.2"\n'
    (package / "Cargo.toml").write_text(text)
    (package / "📋️project.json").write_text(json.dumps({"name": f"@semio-tech/repo-dashboard-console-{name}-rs", "tags": ["scope:framework", "language:rust"]}, indent=2) + "\n")

def module(name, folder): return f'#[path = "{folder}/🦀️.rs"]\npub mod {name};\n'

(C / "🗂️projects/🦀️.rs").write_text("""//! 🗂️ Projections of the repository the console shows: catalog, builds, durations, dependencies, the project graph and freshness.
use console_host::{local_id, now, utc_ms};
use serde_json::{json, Value};
use std::path::Path;

""" + module("builds", "🏗️builds") + module("catalog", "📁️catalog") + module("dag", "🕸️dag") + module("dependencies", "🔗️dependencies") + module("durations", "⏱️durations") + module("freshness", "🌿️freshness"))

(C / "📡️fleet/🦀️.rs").write_text("""//! 📡️ Observations of the fleet the console shows: machines, live activity, power plugs, artifacts and the critical path.
use console_host::{now, valid_origin};
use console_projects::catalog as projects;
use serde_json::{json, Value};
use std::{env, fs, path::Path};

""" + module("activity", "🫀️activity") + module("artifacts", "📦️artifacts") + module("critical", "🎯️critical") + module("machines", "🖧️machines") + module("shelly", "🔌️shelly"))

machines = C / "📡️fleet/🖧️machines/🦀️.rs"
text = machines.read_text().replace("pub fn observe(root: &Path)", """fn record(path: &Path) -> Option<Value> {
    serde_json::from_slice(&readiness::read_record(path, RECORD_LIMIT)?).ok()
}

pub fn observe(root: &Path)""", 1)
text = text.replace("mod inventory;\n", "mod inventory;\nuse super::valid_origin;\n", 1)
machines.write_text(text)

kernel = C / "🧠️kernel/🦀️.rs"
kernel.write_text(kernel.read_text().replace("machines::local_id", "host::local_id"))

dash = DASH / "📦️packages/🦀️rust/Cargo.toml"
text = dash.read_text()
added = "".join(f'console_{name} = {{ path = "../../🎛️console/{folder}/📦️packages/🦀️rust", package = "semio-framework-repo-dashboard-console-{name}" }}\n' for name, folder in [("kernel", "🧠️kernel"), ("terminal", "⌨️terminal"), ("web", "🌐️web")])
text = text.replace("[dependencies]\n", "[dependencies]\n" + added, 1)
dash.write_text(text)

prefix = "🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🎛️console/"
workspace = ROOT / "Cargo.toml"
text = workspace.read_text()
anchor = '    "🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/📊️fleet/📦️packages/🦀️rust",\n'
assert text.count(anchor) == 1
text = text.replace(anchor, "".join(f'    "{prefix}{folder}/📦️packages/🦀️rust",\n' for folder, *_ in CRATES.values()) + anchor)
workspace.write_text(text)

owners = ROOT / "📋️build-owners.json"
text = owners.read_text()
marker = '    {\n      "name": "@semio-tech/repo-dashboard-core-rs",'
assert text.count(marker) == 1
rows = "".join(f'''    {{
      "name": "@semio-tech/repo-dashboard-console-{name}-rs",
      "root": "{prefix}{folder}/📦️packages/🦀️rust",
      "manifest": "{prefix}{folder}/📦️packages/🦀️rust/📋️project.json",
      "packages": []
    }},
''' for name, (folder, *_) in sorted(CRATES.items()))
owners.write_text(text.replace(marker, rows + marker))

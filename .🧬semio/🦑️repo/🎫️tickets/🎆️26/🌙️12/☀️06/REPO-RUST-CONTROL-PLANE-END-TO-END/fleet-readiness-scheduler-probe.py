"""🧪 Exercise the current Rust readiness and named placement against their shared fixtures."""

import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

root = Path.cwd()
archive = Path(sys.argv[1]).resolve(strict=True)
ticket = Path(__file__).resolve().parent
repo = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules"
library = repo / "📚️library"
build = library / "🏗️build"
regex = library / "🔍️discovery/🔡️js-regex"
placement = build / "🌐️remote-execution/🚀️offload/🛰️remote-operation/🎯️placement/🦀️.rs"
readiness = build / "🚢️fleet-status/🩺️why-not-ready/🦀️.rs"
store = (repo / "🎛️dashboard/📊️fleet/📂️store/🦀️.rs").read_text(encoding="utf-8")
renderer = store[store.index("pub fn format_template("):].split("\n}\n", 1)[0] + "\n}"

def module(name, location):
    return f"#[path={json.dumps(str(location), ensure_ascii=False)}] pub mod {name};\n"

code = """
extern crate self as semio_framework_repo_js_regex;
extern crate self as semio_framework_repo_dashboard_fleet;

pub use regex::Regex;
mod readers { pub mod native { """ + renderer + """ } }
mod workers {
    pub fn confirms_named_setup(_: &std::path::Path, _: &str, _: u64, _: Option<u64>) -> bool {
        unreachable!("physical worker reads are outside this fixture");
    }
}
""" + module("regex", regex / "🦀️.rs") + module("remote_placement", placement) + module("readiness", readiness)

environment = {**os.environ, "CARGO_MANIFEST_DIR": str(regex / "📦️packages/🦀️rust")}
compiler = sys.argv[2:]
if not compiler:
    compiler = ["repo", "tools", "exec", "--light", "rustc", "--"]
externs = []
for name in ("serde", "serde_json", "semio_framework_schema_validator"):
    for suffix in ("rlib", "rmeta"):
        artifact, = archive.glob(f"lib{name}-*.{suffix}")
        externs.extend(["--extern", f"{name}={artifact}"])
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="scheduler-readiness-", dir=generated) as scratch:
    executable = Path(scratch) / ("probe.exe" if os.name == "nt" else "probe")
    subprocess.run([*compiler, "--edition=2021", "--test", "-Awarnings", "-Cdebuginfo=0",
                    f"-Ldependency={archive}", *externs, "-", "-o", str(executable)],
                   env=environment, input=code, encoding="utf-8", check=True)
    for name in ("scheduler_registration_matches_the_neutral_fixture", "named_decisions_match_the_neutral_fixture",
                 "bilingual_blockers_match_the_python_vectors", "current_setup_requires_a_fresh_readiness_record"):
        subprocess.run([str(executable), name, "--nocapture"], check=True)

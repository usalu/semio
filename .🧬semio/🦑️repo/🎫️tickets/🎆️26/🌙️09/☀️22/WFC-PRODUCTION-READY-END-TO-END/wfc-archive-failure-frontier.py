from pathlib import Path
import json
import os
import re
import sqlite3
import subprocess
import tomllib

ticket = Path(__file__).parent
rows = json.loads((ticket / "wfc-archive-failure-frontier.json").read_text())
source = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧾️document/📜️history/💧️hydration/🚶️hydration-step/✉️edit-decoding/🦀️.rs").read_text()
start = source.index("    pub(super) fn step_decode_forward(")
frontier = source[start:source.index("        let inverse=", start)]
guards = re.findall(r"if ([^{\n]+)\{(?:return )?self\.reject\(MemberOpenDiagnostic::Replay\)", frontier)
assert len(guards) == 2, guards
with sqlite3.connect(":memory:") as db:
    observed = db.execute("select json_extract(value,'$[0]') or json_extract(value,'$[1]') or json_extract(value,'$[2]') from json_each(?) order by cast(key as integer)", (json.dumps(rows),)).fetchall()
assert observed == [(int(row[3]),) for row in rows]
rust_rows = ",".join("(" + ",".join(str(flag).lower() for flag in row) + ")" for row in rows)
rust = """#![allow(dead_code)]
struct Hydration { original_failure: Option<()>, original_context_failure: Option<()>, domain: bool }
impl Hydration {
    fn has_original_failure_to_retire(&self) -> bool {
        self.original_failure.is_some() || self.original_context_failure.is_some() || self.domain
    }
    fn before(&self) -> bool { GUARD_BEFORE }
    fn after(&self) -> bool { GUARD_AFTER }
}
fn main() {
    for (native, context, domain, expected) in [ROWS] {
        let state = Hydration { original_failure: native.then_some(()), original_context_failure: context.then_some(()), domain };
        assert_eq!((state.before(), state.after()), (expected, expected), "native={native}, context={context}, domain={domain}");
    }
}
""".replace("GUARD_BEFORE", guards[0]).replace("GUARD_AFTER", guards[1]).replace("ROWS", rust_rows)
out = ticket / "🗑️generated"
source_path = out / "wfc-archive-failure-frontier.rs"
executable = out / ("wfc-archive-failure-frontier.exe" if os.name == "nt" else "wfc-archive-failure-frontier")
source_path.write_text(rust)
repo = os.environ.get("SEMIO_REPO_BIN", "repo")
rustup = os.environ.get("SEMIO_RUSTUP", "rustup")
channel = tomllib.loads(Path("rust-toolchain.toml").read_text())["toolchain"]["channel"]
subprocess.run([repo, "capacity", "run", "--memory=256", "--", rustup, "run", channel, "rustc", "--edition=2021", source_path, "-o", executable], check=True)
subprocess.run([repo, "capacity", "run", "--memory=128", "--", executable], check=True)
print(f"{len(rows)} exact replay-frontier guards match SQLite")

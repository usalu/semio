import json
import os
from pathlib import Path
import re
import shutil
import sqlite3
import subprocess
from tempfile import TemporaryDirectory
import tomllib

TICKET = Path(__file__).parent
DECLARATION = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration")
PLACEMENT = DECLARATION / "🪟️surface/✏️artifact-editor-trait/🦀️.rs"
DISPATCH = DECLARATION / "📋️clipboard/🦀️.rs"

cases = json.loads((TICKET / "clipboard-placement-contract.json").read_text())["cases"]
with sqlite3.connect(":memory:") as db:
    for case in cases:
        observed = db.execute(
            """select case :editor when 'default' then :requested when 'selection' then :selected end,
                      case :editor when 'refuse' then 0 else 1 end""",
            case,
        ).fetchone()
        assert observed == (case["destination"], case["writes"]), case

default_hook = re.search(r"(?m)^    fn paste_placement\([^\n]*\n[^\n]*\n    }", PLACEMENT.read_text())[0]
dispatcher = "\n".join(line for line in DISPATCH.read_text().splitlines() if "E::paste_placement(" in line or "E::paste_emit_into(" in line)
assert len(dispatcher.splitlines()) == 2

source = r"""
use std::sync::atomic::{AtomicUsize, Ordering};
static WRITES: AtomicUsize = AtomicUsize::new(0);
#[derive(Debug)]
struct ClipboardError;
struct ArtifactView<'a, T> { _snapshot: &'a T }
struct ConfigView<'a, T> { _snapshot: &'a T }
struct InteractionView<'a>(&'a str);
struct PastePlacement(String);

trait ArtifactEditor {
 type Snapshot;
 type Config;
 DEFAULT_HOOK

 fn paste_emit_into(
  _doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>,
  _view: &InteractionView<'_>, _fragment: &(), placement: &PastePlacement,
 ) -> Result<String, ClipboardError> {
  WRITES.fetch_add(1, Ordering::SeqCst);
  Ok(placement.0.clone())
 }
}
struct DefaultEditor;
impl ArtifactEditor for DefaultEditor { type Snapshot = (); type Config = (); }
struct TargetEditor;
impl ArtifactEditor for TargetEditor {
 type Snapshot = (); type Config = ();
 fn paste_placement(
  _doc: &ArtifactView<'_, ()>, _cfg: &ConfigView<'_, ()>, view: &InteractionView<'_>,
  _placement: PastePlacement,
 ) -> Result<PastePlacement, ClipboardError> {
  if view.0 == "missing" { return Err(ClipboardError); }
  Ok(PastePlacement(view.0.to_owned()))
 }
}
fn paste_refusal(error: ClipboardError) -> ClipboardError { error }
fn dispatch<E: ArtifactEditor<Snapshot = (), Config = ()>>(
 requested: &str, selected: &str,
) -> Result<String, ClipboardError> {
 let document = &ArtifactView { _snapshot: &() };
 let config = &ConfigView { _snapshot: &() };
 let view = InteractionView(selected);
 let fragment = ();
 let placement = PastePlacement(requested.to_owned());
 DISPATCHER
}
fn case<E: ArtifactEditor<Snapshot = (), Config = ()>>(
 requested: &str, selected: &str, destination: Option<&str>, writes: usize,
) {
 WRITES.store(0, Ordering::SeqCst);
 let result = dispatch::<E>(requested, selected);
 assert_eq!(result.as_deref().ok(), destination);
 assert_eq!(WRITES.load(Ordering::SeqCst), writes);
}
fn main() { CASES }
"""
def rust_case(case):
    editor = "DefaultEditor" if case["editor"] == "default" else "TargetEditor"
    dest = "None" if case["destination"] is None else f"Some({json.dumps(case['destination'])})"
    return f"case::<{editor}>({json.dumps(case['requested'])}, {json.dumps(case['selected'])}, {dest}, {case['writes']});"

source = source.replace("DEFAULT_HOOK", default_hook).replace("DISPATCHER", dispatcher).replace("CASES", "\n".join(map(rust_case, cases)))
generated = TICKET / "🗑️generated"
generated.mkdir(exist_ok=True)
toolchain = tomllib.loads(Path("rust-toolchain.toml").read_text())["toolchain"]["channel"]
rustup = Path(os.environ.get("RUSTUP_HOME", str(Path.home() / ".rustup")))
compiler = "rustc.exe" if os.name == "nt" else "rustc"
rustc = next(rustup.glob(f"toolchains/{toolchain}-*/bin/{compiler}"), None) or shutil.which(compiler)
assert rustc is not None, "The repository Rust compiler is unavailable."
with TemporaryDirectory(dir=generated) as directory:
    path = Path(directory)
    unit = path / "placement.rs"
    unit.write_text(source)
    binary = path / ("placement.exe" if os.name == "nt" else "placement")
    subprocess.run([str(rustc), "--edition=2024", str(unit), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
print(f"{len(cases)} clipboard placement cases agree with SQLite and the production Rust hook and dispatcher.")

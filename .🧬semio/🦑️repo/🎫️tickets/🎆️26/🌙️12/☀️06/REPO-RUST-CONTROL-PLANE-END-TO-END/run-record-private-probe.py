"""🔒 Qualify the exact native run-record permissions through one retained-dependency rustc invocation."""
from argparse import ArgumentParser
import json
import os
from pathlib import Path
import subprocess
import tempfile

parser = ArgumentParser(description=__doc__)
parser.add_argument("--execute", action="store_true", help="Run the compiler and disposable fixture")
parser.add_argument("--workspace", type=Path, default=Path.cwd())
parser.add_argument("--dependency-root", action="append", type=Path, default=[],
                    help="A retained q6 release/deps or compiler-unit build directory")
parser.add_argument("--serde-json-rlib", type=Path, help="Select one retained serde_json if roots contain several builds")
args = parser.parse_args()
workspace = args.workspace.resolve()
process = workspace / "🧰️framework/🔨️modules/🏃️process"
owner = process / "🏗️build/📜️run-record"
ticket = Path(__file__).parent.resolve()
source = (owner / "🦀️.rs").read_text()
session = (process / "🪪️agent-sessions/🦀️.rs").read_text()
schema = owner / "🧬️schema/🔣️.json"
fixture = owner / "🧪️tests/🧫️fixtures/🔣️.json"


def between(text, begin, end):
    assert text.count(begin) == 1, begin
    start = text.index(begin)
    return text[start:text.index(end, start + len(begin))]


def line(text, prefix):
    return next(row for row in text.splitlines() if row.startswith(prefix))


policy_modes = json.loads(schema.read_bytes())["definitions"]["Policy"]["const"]["privateStorage"]
vectors = json.loads(fixture.read_bytes())["privateStorage"]
assert policy_modes == {key: vectors[key] for key in ("directoryMode", "fileMode")}
assert source.index("create_run_directory(&directory).ok()?;") < source.index("let file = open_output(&directory.join")
assert "write_record(&directory, &record).ok()?;" in source
assert "atomic(&directory.join(text(&policy()[\"recordFile\"]))" in source

rust = r"""
use serde_json::{json,Value};
use std::fs::{self,File,OpenOptions};
use std::io::{self,Write};
use std::path::{Path,PathBuf};
use std::sync::LazyLock;
"""
rust += line(source, "static SCHEMA:").replace('"🧬️schema/🔣️.json"', json.dumps(str(schema), ensure_ascii=False)) + "\n"
rust += "\n".join(line(session, start) for start in ("pub fn text(", "pub fn number(")) + "\n"
rust += line(source, "fn policy()") + "\n"
rust += between(source, "fn private_file_mode(", "pub struct Run {")
rust += between(session, "pub fn atomic(", "\nstruct Lock")
rust += "const FIXTURE:&str=include_str!(" + json.dumps(str(fixture), ensure_ascii=False) + ");\n"
rust += r"""
#[cfg(unix)]
fn mode(path:&Path,expected:u32) {
    use std::os::unix::fs::PermissionsExt;
    assert_eq!(fs::metadata(path).unwrap().permissions().mode()&0o777,expected,"{}",path.display());
}
#[cfg(not(unix))]
fn mode(_: &Path,_:u32) {}
fn main() {
    let dir = PathBuf::from(std::env::args_os().nth(1).unwrap()).join("record");
    let vectors:Value=serde_json::from_str(FIXTURE).unwrap();
    let expected=&vectors["privateStorage"];
    let file_mode=number(&expected["fileMode"]) as u32;
    create_run_directory(&dir).unwrap();
    mode(&dir,number(&expected["directoryMode"]) as u32);
    assert_eq!(create_run_directory(&dir).unwrap_err().kind(),io::ErrorKind::AlreadyExists);
    let output=dir.join(text(&policy()["outputFile"]));
    let record=dir.join(text(&policy()["recordFile"]));
    let temporary=dir.join(format!("{}.{}.tmp",text(&policy()["recordFile"]),std::process::id()));
    let mut out=open_output(&output,true).unwrap();
    out.write_all(b"fixture output\n").unwrap();
    drop(out);
    mode(&output,file_mode);
    assert_eq!(open_output(&output,true).unwrap_err().kind(),io::ErrorKind::AlreadyExists);
    assert_eq!(fs::read(&output).unwrap(),b"fixture output\n");
    write_record(&dir,&json!({"state":"running"})).unwrap();
    mode(&record,file_mode);
    assert!(!temporary.exists());
    fs::write(&temporary,b"another writer").unwrap();
    assert_eq!(write_record(&dir,&json!({"state":"finished"})).unwrap_err().kind(),io::ErrorKind::AlreadyExists);
    assert_eq!(fs::read(&temporary).unwrap(),b"another writer");
    assert_eq!(fs::read(&record).unwrap(),br#"{"state":"running"}"#.iter().copied().chain([b'\n']).collect::<Vec<_>>());
    fs::remove_file(temporary).unwrap();
    write_record(&dir,&json!({"state":"finished"})).unwrap();
    mode(&record,file_mode);
    assert_eq!(serde_json::from_slice::<Value>(&fs::read(&record).unwrap()).unwrap()["state"],"finished");
    fs::remove_file(&output).unwrap();
    open_output(&output,false).unwrap();
    mode(&output,file_mode);
}
"""

roots = [path.resolve() for path in args.dependency_root]
roots.extend(
    path for path in sorted((workspace / ".cache/b/r/m/u/l/q6ffd49/t").glob("*/release/deps"))
    if path.is_dir() and path not in roots
)
for root in roots:
    if not root.is_dir():
        parser.error(f"Retained dependency directory does not exist: {root}")
known = ("serde_json", "serde_core", "serde", "serde_derive", "itoa", "memchr", "zmij")
out = {root for root in roots}
for root in roots:
    out.update(path for name in known for path in (root / name).glob("*/out"))
candidates = sorted(path for directory in out for path in directory.glob("libserde_json-*.rlib"))
if args.serde_json_rlib:
    serde = args.serde_json_rlib.resolve()
    if not serde.is_file():
        parser.error(f"Retained serde_json library does not exist: {serde}")
    out.add(serde.parent)
else:
    serde = candidates[0] if len(candidates) == 1 else None
print(f"Extracted production functions and {len(vectors['creationUmasks'])} permission vectors.")
print(f"{len(out)} retained dependency directories, {len(candidates)} candidate serde_json libraries.")
if not args.execute:
    raise SystemExit(0)
if serde is None:
    parser.error("Pass retained q6 dependency directories and select exactly one serde_json build.")

search = [word for directory in sorted(out) for word in ("-L", f"dependency={directory}")]
artefacts = [serde]
if serde.with_suffix(".rmeta").exists():
    artefacts.append(serde.with_suffix(".rmeta"))
extern = [word for path in artefacts for word in ("--extern", f"serde_json={path}")]
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="run-mode-", dir=generated) as scratch:
    directory = Path(scratch)
    binary = directory / ("probe.exe" if os.name == "nt" else "probe")
    subprocess.run(["repo", "tools", "exec", "--light", "rustc", "--", "--edition=2021", *search, *extern,
                    "-", "-o", binary], input=rust, text=True, check=True, cwd=workspace)
    for mask in vectors["creationUmasks"] if os.name == "posix" else [0]:
        case = directory / str(mask)
        case.mkdir()
        options = {"umask": mask} if os.name == "posix" else {}
        subprocess.run([binary, case], check=True, **options)
        print(f"creation umask {mask:03o} passed")

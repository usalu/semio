import json
from pathlib import Path
import re
import sqlite3
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
repo = next(path for path in ticket.parents if (path / "🧰️framework").is_dir())
daemon = repo / "🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🌀️daemon"
replay = (daemon / "📼️replay/🦀️.rs").read_text()
supervisor = (daemon / "🧠️supervisor/🦀️.rs").read_text()
startup = supervisor[supervisor.index("pub fn new(root:"):supervisor.index("/// 📋 The sessions in the order")]
assert startup.count("replay::sweep_logs(") == 1 and "SessionLog::restore(" not in startup
assert startup.index("journal.append(") < startup.index("replay::sweep_logs(") < startup.index("SessionLog::restore_scanned(")
data = json.loads((ticket / "dashboard-cold-log-scan.json").read_text())
db = sqlite3.connect(":memory:")
db.execute("create table log(stem text, name text, segment integer, bytes integer)")
db.execute("create table keep(stem text primary key)")
db.executemany("insert into keep values (?)", [(key,) for key in data["keep"]])
for name, size in data["files"].items():
    stem, _, suffix = name.rpartition(".")
    segment = None
    if suffix == "log":
        stem, _, text = stem.rpartition(".")
        segment = int(text) if text.isdecimal() else None
    if suffix in ("log", "marks"):
        db.execute("insert into log values(?,?,?,?)", (stem, name, segment, size))
picked = db.execute("""select stem,segment,bytes from (
 select stem,segment,bytes,row_number() over(partition by stem order by segment desc, bytes desc) rank
 from log join keep using(stem) where segment is not null
) where rank=1""").fetchall()
assert {stem: [segment, size] for stem, segment, size in picked} == data["latest"]
assert [name for name, in db.execute("select name from log where stem not in (select stem from keep) order by name")] == data["retired"]
print(f"SQLite {sqlite3.sqlite_version}: latest tuples and exact retired files matched", flush=True)

def function(name):
    return re.search(r"^(?:pub )?fn " + name + r"[^\n]*\n(?:.*\n)*?^}", replay, re.MULTILINE).group()

rust = r"""
use ::std::collections::{BTreeMap, BTreeSet};
use ::std::path::Path;
use ::std::sync::atomic::{AtomicUsize, Ordering};
static OPENS: AtomicUsize = AtomicUsize::new(0);
static ENTRIES: AtomicUsize = AtomicUsize::new(0);
mod std {
    pub mod fs {
        pub use ::std::fs::{metadata,remove_file};
        pub fn read_dir(path: &::std::path::Path) -> ::std::io::Result<impl Iterator<Item=::std::io::Result<::std::fs::DirEntry>>> {
            super::super::OPENS.fetch_add(1,super::super::Ordering::Relaxed);
            Ok(::std::fs::read_dir(path)?.inspect(|_| { super::super::ENTRIES.fetch_add(1,super::super::Ordering::Relaxed); }))
        }
    }
}
"""
rust += function("segments") + "\n" + function("sweep_logs") + "\n"
rust += r"""
fn counts() -> (usize,usize) {
    (OPENS.swap(0,Ordering::Relaxed), ENTRIES.swap(0,Ordering::Relaxed))
}
fn main(){
 let root=::std::env::args_os().nth(1).unwrap();
 let root=Path::new(&root);
 let scale=root.join("scale");
 ::std::fs::create_dir(&scale).unwrap();
"""
def literal(text):
    return json.dumps(text)

for name, length in data["files"].items():
    rust += f'::std::fs::write(root.join({literal(name)}), vec![0u8; {length}]).unwrap();\n'
rust += "let keep=BTreeSet::from([" + ",".join(literal(s) + ".to_owned()" for s in data["keep"]) + "]);\n"
rust += """let old: BTreeMap<_,_> = keep.iter().filter_map(|stem| segments(root,stem).last().copied().map(|last|(stem.as_str(),last))).collect();
counts();
let actual=sweep_logs(root,&keep);
assert_eq!(counts().0,1);
assert_eq!(old,actual);
"""
rust += "assert_eq!(actual,BTreeMap::from([" + ",".join(f"({literal(stem)},({segment},{size}))" for stem,(segment,size) in data["latest"].items()) + "]));\n"
for name in data["files"]:
    rust += f'assert_eq!(root.join({literal(name)}).exists(),{str(name not in data["retired"]).lower()});\n'

rust += f'let sessions = {data["scaleSessions"]};\n'
rust += r"""
 let keep: BTreeSet<_> = (0..sessions).map(|id| format!("session.{id}")).collect();
 for stem in &keep {
    for slot in 0..2 {
      ::std::fs::write(scale.join(format!("{stem}.{slot}.log")), b"x").unwrap();
    }
 }
 let legacy: BTreeMap<_,_> = keep.iter().map(|stem| (stem.as_str(),segments(&scale,stem)[1])).collect();
 assert_eq!(sweep_logs(&scale,&keep),legacy);
 let old = counts();
 assert_eq!(sweep_logs(&scale,&keep),legacy);
 let new = counts();
 assert_eq!(old,(sessions+1, 2*sessions*(sessions+1)));
 assert_eq!(new,(1, 2*sessions));
 println!("physical parity and scan reduction: {old:?} -> {new:?} (directory opens, entries visited)");
}
"""
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="cold-log-", dir=generated) as directory:
    binary = Path(directory) / "probe"
    files = Path(directory) / "files"
    files.mkdir()
    subprocess.run([sys.argv[1], *sys.argv[2:], "--edition=2024", "-o", str(binary), "-"], input=rust, text=True, timeout=30, check=True)
    subprocess.run([str(binary), str(files)], timeout=15, check=True)

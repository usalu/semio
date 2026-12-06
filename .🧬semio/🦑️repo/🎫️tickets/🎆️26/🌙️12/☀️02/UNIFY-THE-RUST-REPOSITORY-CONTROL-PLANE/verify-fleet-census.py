"""📂 Compare the production Rust directory census against physical entries and SQLite."""
import json
from pathlib import Path
import sqlite3
import subprocess
import tempfile

ticket = Path(__file__).resolve().parent
fleet = next(Path.cwd().glob("🧰*/🛍*/🦑*/🔨*/🎛*dashboard/📊*fleet"))
fixture = json.loads(next(fleet.glob("🧪*tests/🔬*unit/origin-census.json")).read_bytes())
store = next(fleet.glob("📂*store/🦀*.rs")).read_text()
production = store[store.index("pub fn origin_names("):store.index("fn read_json(")]
work = ticket / "🗑️generated"
with tempfile.TemporaryDirectory(dir=work) as temporary, sqlite3.connect(":memory:") as db:
    root = Path(temporary)
    probe = root / "probe.rs"
    probe.write_text("mod store { use std::path::Path; " + production + """}
fn main() {
    let path = std::path::PathBuf::from(std::env::args_os().nth(1).unwrap());
    let after:usize = std::env::args().nth(2).unwrap().parse().unwrap();
    let seen = std::cell::Cell::new(0);
    let result = store::origin_names_until(&path, usize::MAX, |_| {seen.set(seen.get()+1);true}, ||seen.get() >= after);
    match result {
        Err(err) => println!("{:?} {}", err.kind(), seen.get()),
        Ok((rows, true)) => println!("{}", rows.join(",")),
        _ => panic!("incomplete listing"),
    }
}""")
    rustc = Path.home()/".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc"
    binary = root/"probe"
    subprocess.run([rustc,probe,"--edition=2021","-o",binary],check=True)
    physical = root/"origins"
    physical.mkdir()
    for name in fixture["directories"]: (physical/name).mkdir()
    for name in fixture["files"]: (physical/name).touch()
    db.execute("create table entries(name text, directory integer)")
    db.executemany("insert into entries values(?,?)",[(p.name,p.is_dir()) for p in physical.iterdir()])
    ordered = [s for s, in db.execute("select name from entries where directory order by name")]
    assert ordered == fixture["expected"]
    def observe(path, after):
        return subprocess.check_output([binary,path,str(after)],text=True).strip()
    assert observe(physical,100).split(",") == ordered
    assert observe(physical,fixture["cancelAfter"]) == "Interrupted 1"
    assert observe(root/"absent",0) == "Interrupted 0"
    assert observe(root/"absent",1) == "NotFound 0"
    print("Physical census, SQLite order, mid-census cancellation, prior cancellation and missing root passed")

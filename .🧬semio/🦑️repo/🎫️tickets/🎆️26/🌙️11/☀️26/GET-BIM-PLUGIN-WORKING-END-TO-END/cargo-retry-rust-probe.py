import json
from pathlib import Path
import subprocess
import sys

ticket = Path(__file__).resolve().parent
result_dir = ticket / "🗑️generated"
patch = (ticket / "cargo-retry-volume.patch").read_text().splitlines()
first = next(i for i, line in enumerate(patch) if line.startswith("+        let mut result = run();"))
last = next(i for i, line in enumerate(patch[first:], first) if line.startswith("         retire.set("))
loop = "\n".join(line[1:] for line in patch[first:last] if line.startswith("+"))
assert "lanes::volume_bytes(path)" in loop and "while result.full && tries < retries" in loop
rows = json.loads((ticket / "cargo-retry-volume-vectors.json").read_bytes())

def option(free):
    return "None" if free is None else f"Some({free})"

header = r"""
use std::{cell::Cell, path::PathBuf};
#[derive(Clone,Copy)]
struct Run { code: i32, full: bool }
struct Placed { target: PathBuf, build: PathBuf, temporaries: PathBuf }
struct Context<'a> { compile: bool, stop: &'a dyn Fn() -> bool }
thread_local! { static FREE: Cell<[Option<u64>;3]> = const { Cell::new([None;3]) }; }
mod lanes {
    use std::path::Path;
    pub fn volume_bytes(path: &Path) -> Option<(u64,u64)> {
        let index = match path.to_str().unwrap() { "target"=>0, "build"=>1, "temporary"=>2, _=>panic!() };
        super::FREE.with(|state| state.get()[index]).map(|free|(0,free))
    }
}
mod shards {
    use std::ops::Index;
    struct Number;
    pub struct Policy;
    impl Number { pub fn as_i64(&self) -> Option<i64> { Some(1) } }
    impl Index<&str> for Policy {
        type Output = Number;
        fn index(&self, key: &str) -> &Number { assert_eq!(key,"outOfSpaceRetries"); static VALUE:Number=Number; &VALUE }
    }
    pub fn critical_host_free_bytes() -> u64 { 8 << 30 }
    pub fn recovery() -> Policy { Policy }
}
fn message(key:&str,_:&[(&str,String)]) -> String { key.to_owned() }
fn scenario(compile:bool, selected:bool, cancelled:bool, initial:i32, full:bool, free:[Option<u64>;3]) -> (i32,i32,i32,bool) {
    FREE.with(|state|state.set(free));
    let collects=Cell::new(0);
    let runs=Cell::new(0);
    let stop=|| cancelled && collects.get()>0;
    let context=Context{compile,stop:&stop};
    let placed=selected.then(||Placed{target:"target".into(),build:"build".into(),temporaries:"temporary".into()});
    let store=PathBuf::new();
    let collect=|_:&std::path::Path,_:u64,_:&dyn Fn()->bool| collects.set(collects.get()+1);
    let run=|| {
        let attempt=runs.get();
        runs.set(attempt+1);
        if attempt==0 { Run{code:initial,full} } else { Run{code:0,full:false} }
    };
"""
header = header.replace("    struct Number;", "    pub struct Number;")
old_loop = """
    let mut result = run();
    if result.full {
        collect(&store.join("u"), shards::critical_host_free_bytes(), context.stop);
        result = run();
    }
"""
body = """
    (runs.get(),collects.get(),result.code,result.full)
}
fn main(){
"""
for row in rows:
    fields = [str(row[k]).lower() for k in ("compile","selected","cancelled","first","full")]
    free = ",".join(option(value) for value in row["free"])
    expected = ",".join(str(row[k]).lower() for k in ("expectedRuns","expectedCollects","expectedCode","expectedFull"))
    name = json.dumps(row["name"])
    body += f'assert_eq!(scenario({",".join(fields)},[{free}]),({expected}),"{{}}",{name});\n'

compiler = Path.home()/".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc"
assert compiler.resolve().is_file()
for label, logic in (("current", old_loop), ("candidate", loop)):
    src = result_dir / f"cargo-retry-{label}.rs"
    exe = result_dir / f"cargo-retry-{label}"
    src.write_text(header + logic + body + "}\n")
    subprocess.run([str(compiler), "--edition=2024", "-Awarnings", str(src), "-o", str(exe)], check=True)
    tested = subprocess.run([str(exe)], capture_output=True, text=True)
    if label == "candidate":
        assert tested.returncode == 0, tested.stderr
    else:
        assert tested.returncode != 0 and "short-after-recovery" in tested.stderr, tested.stderr
    print(label, tested.returncode, "historical regression reproduced" if label=="current" else f"{len(rows)} exact retry loop cases passed", flush=True)

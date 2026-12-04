from pathlib import Path
import subprocess

root = Path(__file__).resolve().parents[7]
ticket = Path(__file__).resolve().parent
generated = next(path for path in ticket.iterdir() if path.name.endswith("generated"))
source = (root / "🧰️framework/🛍️products/💻️os/🔨️modules/🏃️run/🏗️bootstrap/🦀️.rs").read_text(encoding="utf-8")
start = source.index("struct Args {")
end = source.index("fn main()", start)
prefix = """use std::path::PathBuf;
mod protocol {
 #[derive(Default)]
 pub enum MergePolicy { LaissezFaire, #[default] Normal, Vigilant }
}
"""
suffix = """fn main() {
 match parse_args() {
  Ok(a) => println!("ok watch={} node={}", a.watch, a.only_node.unwrap_or_default()),
  Err(e) => { eprintln!("{}",e); std::process::exit(2); }
 }
}
"""
rs = generated / "studio-parser-witness.rs"
exe = generated / "studio-parser-witness.exe"
rs.write_text(prefix + source[start:end] + suffix, encoding="utf-8")
subprocess.run(["repo","tools","exec","--light","rustup","--","run","nightly-2026-07-20","rustc","--edition=2021","-Awarnings",str(rs),"-o",str(exe)],cwd=root,check=True)

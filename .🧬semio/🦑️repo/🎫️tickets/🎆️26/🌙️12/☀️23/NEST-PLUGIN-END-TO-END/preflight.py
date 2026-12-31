from pathlib import Path
import sqlite3, subprocess, sys
root = Path.cwd()
ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
model = (root / "🧰️framework/🔨️modules/🚪️io/🪶️sqlite-snapshot/🏛️model/🦀️.rs").read_text()
lex = model[model.index("#[derive(Clone)]\npub struct Token"):model.index("pub fn schema_matches")]
parse = model[model.index("#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub enum SqliteAffinity"):model.index("pub fn value_size")]
method = model[model.index("    pub fn from_schema(sql: &str)"):model.index("    pub fn table(&self")]
source = """#![allow(dead_code)]
use std::collections::BTreeSet;
type Result<T> = std::result::Result<T, String>;
fn invalid(reason: &str) -> String { format!("invalid relational SQLite: {reason}") }
struct SqliteTable { name: String, sql: String, rows: Vec<()> }
struct SqliteDatabase { tables: Vec<SqliteTable> }
impl SqliteDatabase {
""" + method + "}\n" + lex + parse + """
fn main() { for path in std::env::args().skip(1) { let text = std::fs::read_to_string(&path).unwrap(); match SqliteDatabase::from_schema(&text) { Ok(db) => println!("PASS {}: {} tables", path, db.tables.len()), Err(err) => { eprintln!("FAIL {}: {}", path, err); std::process::exit(1); } } } }
"""
rust = generated / "nest_sqlite_preflight.rs"
exe = generated / "nest_sqlite_preflight"
rust.write_text(source)
rustc = next(Path.home().glob(".rustup/toolchains/stable-*/bin/rustc"))
subprocess.run([str(rustc), "--edition=2021", str(rust), "-o", str(exe)], check=True)
base = root / "✏️s/🔌️plugins/🪺️nest/🗿️artifacts"
files = sorted(base.glob("*/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🗄️.sql"))
if len(files) != 2: raise SystemExit(f"Expected 2 schemas; got {len(files)}")
result = subprocess.run([str(exe), *map(str, files)])
for path in files:
    db = sqlite3.connect(":memory:")
    try:
        db.executescript(path.read_text())
        rows = db.execute("SELECT type, name FROM sqlite_schema WHERE name NOT LIKE 'sqlite_%' AND type != 'table'").fetchall()
        implicit = db.execute("SELECT type, name FROM sqlite_schema WHERE type != 'table'").fetchall()
        print(f"SQLite {path}: non-table entries {implicit}", flush=True)
        if rows or implicit: result.returncode = 1
    except sqlite3.Error as error:
        print(f"SQLite FAIL {path}: {error}", flush=True)
        result.returncode = 1
    finally: db.close()
sys.exit(result.returncode)

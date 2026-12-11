"""🧮️ Compare the real Curated row join with SQLite and the former linear lookups."""
import argparse
import os
from pathlib import Path
import re
import sqlite3
import subprocess

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--rustc", type=Path, help="Explicit local compiler when the managed Rust command is unavailable")
args = parser.parse_args()
root = Path.cwd()
path = root / "✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🧺️curated/🦀️.rs"
join_rows = re.search(r"pub fn curated_rows\([\s\S]*?^\}", path.read_text(), re.M).group()
size = 6000
with sqlite3.connect(":memory:") as oracle:
    oracle.execute("CREATE TABLE stock(id INTEGER PRIMARY KEY, label TEXT)")
    oracle.execute("CREATE TABLE curated(seq INTEGER, id INTEGER)")
    oracle.executemany("INSERT INTO stock VALUES (?, ?)", ((id_, f"Kind {id_}") for id_ in range(size)))
    oracle.executemany("INSERT INTO curated VALUES (?, ?)", enumerate(range(size - 1, -1, -2)))
    expected = os.linesep.join(row[0] for row in oracle.execute("SELECT stock.label FROM curated JOIN stock USING (id) ORDER BY curated.seq"))
source = f"""
use std::time::Instant;
#[derive(Clone)] pub struct CuratedItem {{ object_id: String, count: u32 }}
#[derive(Clone)] pub struct ObjectKind {{ id: String, name: String, availability: u32 }}
pub struct CurationSnapshot {{ stock: Vec<ObjectKind>, curated: Vec<CuratedItem> }}
struct TableSort {{ column_id: String, direction: SortDirection }}
#[allow(dead_code)] #[derive(PartialEq)] enum SortDirection {{ Asc, Desc }}
struct Filters {{ sort: Option<TableSort> }}
pub struct SourcingCurationConfig {{ filters: Filters }}
const SOURCING_CURATION_CURATED_SORT_COLUMNS: [&str; 3] = ["name", "availability", "count"];
fn stock_of(document: &CurationSnapshot) -> Vec<ObjectKind> {{ document.stock.clone() }}
{join_rows}
fn main() {{
    let stock = (0..{size}).map(|id| ObjectKind {{id: format!("kind-{{id}}"), name: format!("Kind {{id}}"), availability: 5}}).collect();
    let curated = (0..{size}).rev().step_by(2).map(|id| CuratedItem {{object_id: format!("kind-{{id}}"), count: 1}}).collect();
    let document = CurationSnapshot {{stock, curated}};
    let cfg = SourcingCurationConfig {{filters: Filters {{sort: None}}}};
    let started = Instant::now();
    let stock = stock_of(&document);
    let previous: Vec<_> = document.curated.iter().filter_map(|item| stock.iter().find(|row| row.id == item.object_id).map(|row| (item.clone(), row.clone()))).collect();
    let previous_us = started.elapsed().as_micros();
    let started = Instant::now();
    let rows = curated_rows(&document, &cfg);
    let indexed_us = started.elapsed().as_micros();
    assert!(previous.iter().map(|(_, row)| &row.name).eq(rows.iter().map(|(_, row)| &row.name)));
    eprintln!("previous_us={{previous_us}} indexed_us={{indexed_us}}");
    for (_, row) in rows {{ println!("{{}}", row.name); }}
}}
"""
generated = Path(__file__).resolve().parent / "🗑️generated/native-dec10"
generated.mkdir(parents=True, exist_ok=True)
binary = generated / ("curated-index-probe.exe" if os.name == "nt" else "curated-index-probe")
command = ["repo", "tools", "exec", "--light", "rustc", "--"] if args.rustc is None else [str(args.rustc.resolve(strict=True))]
subprocess.run([*command, "--edition=2021", "-O", "--crate-name", "curated_index_probe", "-o", str(binary), "-"], input=source, text=True, check=True)
result = subprocess.run([str(binary)], capture_output=True, text=True, check=True)
assert result.stdout.splitlines() == expected.splitlines()
print(f"{size} stock rows and {size // 2} curated rows match SQLite. {result.stderr.strip()}")

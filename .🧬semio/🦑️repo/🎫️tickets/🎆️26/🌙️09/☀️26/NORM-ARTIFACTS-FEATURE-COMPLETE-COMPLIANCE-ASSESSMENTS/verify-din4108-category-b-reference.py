import csv
import json
import os
from pathlib import Path
import sqlite3
import subprocess
import sys
import tempfile


folder = Path(sys.argv[1])
database = sqlite3.connect(":memory:")
for table, filename, n in (
    ("candidates", "category-b-correspondence.tsv", 88),
    ("fallback", "category-b-fallback.tsv", 8),
):
    with (folder / filename).open(encoding="utf-8", newline="") as stream:
        rows = list(csv.reader(stream, delimiter="\t"))[1:]
    database.execute(f"create table {table} (figure text primary key, value text not null)")
    database.executemany(f"insert into {table} values (?, ?)", rows)
    assert len(rows) == n
assert database.execute("select count(*) from candidates join fallback using (figure)").fetchone() == (0,)
with (folder / "category-reference-tests.tsv").open(encoding="utf-8", newline="") as stream:
    examples = list(csv.DictReader(stream, delimiter="\t"))
queries = [
    (row["case"], row["figure"], row["category_a_evidence"], row["b_absence"])
    for row in examples
]
for table in ("candidates", "fallback"):
    for (figure,) in database.execute(f"select figure from {table} order by figure"):
        queries.append((f"{table}-{figure}", figure, "documented Category A", "documented absence"))
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="din4108-references-", dir=generated) as work:
    source = Path(work) / "probe.rs"
    binary = Path(work) / "probe.exe"
    module = json.dumps((folder / "category-reference.rs").resolve().as_posix(), ensure_ascii=False)
    corpus = json.dumps("\n".join("\t".join(row) for row in queries), ensure_ascii=False)
    source.write_text(rf"""#[path = {module}]
mod category;
fn main() {{
    for row in {corpus}.lines() {{
        let [name, figure, evidence, absence]: [&str; 4] = row.split('\t').collect::<Vec<_>>().try_into().unwrap();
        use category::Reference;
        let outcome = match category::reference(figure, evidence, absence) {{
            Some(Reference::Candidates(ids)) => format!("candidates\t{{ids}}"),
            Some(Reference::Fallback(value)) => format!("fallback\t{{value:.2}}"),
            None => "unverified\t-".into(),
        }};
        println!("{{name}}\t{{outcome}}");
    }}
}}
""", encoding="utf-8")
    subprocess.run([os.environ.get("NORM_WITNESS_RUSTC", "rustc"), "--edition=2024", "-o", binary, source], check=True)
    actual = dict(line.split("\t", 1) for line in subprocess.check_output([binary.resolve()], text=True).splitlines())
    for name, figure, evidence, absence in queries:
        (expected,) = database.execute("""
            select coalesce(
                (select 'candidates' || char(9) || value from candidates where figure=?1 and trim(?2)<>''),
                (select 'fallback' || char(9) || value from fallback where figure=?1 and trim(?2)<>'' and trim(?3)<>''),
                'unverified' || char(9) || '-'
            )
        """, (figure, evidence, absence)).fetchone()
        assert actual[name] == expected, name
    for row in examples:
        assert actual[row["case"]] == row["kind"] + "\t" + row["value"], row
print(f"{len(queries)} DIN Category B lookups agree across production Rust and SQLite")

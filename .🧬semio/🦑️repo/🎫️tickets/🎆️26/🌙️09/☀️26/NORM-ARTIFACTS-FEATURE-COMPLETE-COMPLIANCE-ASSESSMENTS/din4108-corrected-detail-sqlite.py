from pathlib import Path
import csv
import sqlite3

fixture = Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/🌉️bb-2-thermal-bridges/detail-corrigendum.tsv")
rows = list(csv.DictReader(fixture.open(), delimiter="\t"))
db = sqlite3.connect(":memory:")
db.execute("create table refs(figure text, model text, lim real)")
db.executemany("insert into refs values(?,?,?)", [("222", "replacement", .08), ("223", "replacement", .01), ("386", "replacement", .20), ("388", "replacement", .22), ("386", "detailed", -.10), ("388", "detailed", -.10)])
for row in rows:
    result = db.execute("select case when lim is null then 'unverified' when ? <= lim then 'pass' else 'fail' end from (select (select lim from refs where figure=? and model=?) as lim)", (float(row["value"]), row["figure"], row["model"])).fetchone()[0]
    assert result == row["expected"], row
print(f"SQLite checked {len(rows)} corrected detail comparisons")

with fixture.with_name("detail-notes.tsv").open(encoding="utf-8", newline="") as stream:
    notes = list(csv.DictReader(stream, delimiter="\t"))
for row in notes:
    interior = row["entry"] != "DINT-02"
    first, exterior = db.execute("""
        with choices (evidence, first_choice, exterior_choice, has_exterior) as (values (?, ?, ?, ?)),
        status (choice, result) as (values ('yes', 'pass'), ('no', 'fail'))
        select coalesce((select result from status where choice=first_choice and trim(evidence)<>''), 'unverified'),
               case when not has_exterior then '-'
                    else coalesce((select result from status where choice=exterior_choice and trim(evidence)<>''), 'unverified') end
        from choices
    """, (row["evidence"], row["wallMinimum"] if interior else row["material4"], row["exteriorInsulation"], interior)).fetchone()
    assert (first, exterior) == (row["status"], row["exteriorStatus"]), row
print(f"SQLite checked {len(notes)} table-note assessments")

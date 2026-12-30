import json, sqlite3
from pathlib import Path
cases = json.loads((Path(__file__).parent / "🧫️scale-owner-budget.json").read_text())
db = sqlite3.connect(":memory:")
db.execute("create table page(case_name text primary key, bytes integer not null, capacity integer not null, released integer not null default 0)")
for case in cases:
    page, capacity, release = case["page"], case["capacity"], case["release"]
    admitted = capacity >= page and release >= page
    assert admitted == case["admitted"], case["name"]
    if admitted:
        db.execute("insert into page values(?,?,?,0)", (case["name"], case["bytes"], page))
        size = db.execute("select bytes from page where case_name=?", (case["name"],)).fetchone()[0]
        assert 0 <= size <= page
        db.execute("update page set released=capacity where case_name=?", (case["name"],))
        assert db.execute("select capacity=released from page where case_name=?", (case["name"],)).fetchone()[0]
    else:
        assert db.execute("select count(*) from page where case_name=?", (case["name"],)).fetchone()[0] == 0
print(f"{len(cases)} modeled capacity/release cases passed")

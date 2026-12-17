from pathlib import Path
import json, sqlite3
b=Path(__file__).parent
rows=json.loads((b / "retained-recipe-free.json").read_text())
db=sqlite3.connect(":memory:")
for row in rows:
    got=db.execute("select ? and ? and ? and ? and ? = 0", tuple(row[k] for k in ("cut","control","selection","observations","recipes"))).fetchone()[0]
    assert bool(got) == row["expected"], row["id"]
print(len(rows), "cases passed")

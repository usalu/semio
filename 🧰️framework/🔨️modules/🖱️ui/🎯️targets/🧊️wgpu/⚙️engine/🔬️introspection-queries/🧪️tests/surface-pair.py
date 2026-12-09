import csv, sqlite3
from pathlib import Path
rows=list(csv.DictReader((Path(__file__).parent/"surface-pair.csv").open()))
db=sqlite3.connect(":memory:")
for row in rows:
    actual=db.execute("select (?='world' and ?='world' and ?) or (?='canvas' and ?='canvas' and ?)",(row["contract"],row["declaration"],int(row["world"]),row["contract"],row["declaration"],int(row["canvas"]))).fetchone()[0]
    assert actual==int(row["expected"]),row
print(f"{len(rows)} surface pairs match SQLite")

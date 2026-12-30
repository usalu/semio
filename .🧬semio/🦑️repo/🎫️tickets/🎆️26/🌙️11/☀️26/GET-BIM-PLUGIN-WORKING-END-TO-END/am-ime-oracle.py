"""🧮 Check neutral composition vectors with SQLite boolean expressions."""
import json, pathlib, sqlite3
rows=json.loads(pathlib.Path(__file__).with_name("am-ime-vectors.json").read_text())["cases"]
db=sqlite3.connect(":memory:")
for row in rows:
    accepted=db.execute("select not ? and ? in ('ArrowUp','PageDown')",(row["composing"],row["key"])).fetchone()[0]
    assert bool(accepted)==row["result"] and accepted==row["prevented"]==row["commits"]
print("SQLite IME vectors passed")

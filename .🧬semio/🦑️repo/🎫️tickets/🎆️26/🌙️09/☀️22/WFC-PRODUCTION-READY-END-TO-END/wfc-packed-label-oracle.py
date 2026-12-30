import json
import sys
import sqlite3
from pathlib import Path

root = Path(sys.argv[1])
ticket = Path(__file__).parent
fixture = json.loads((ticket / "wfc-packed-label-cases.json").read_text())
descriptor = json.loads((root / "🔌️plugin-modules/🀄️wfc/🔣️.json").read_text())
site = json.loads(Path("✏️s/🧑‍💻dev/🎭️variants/🀄️wfc/🌐️site/🔣️.json").read_text())
db = sqlite3.connect(":memory:")
db.execute("create table ex(kind, standard, subset, id, en, de)")
db.execute("create table tool(app, id, en, de)")
def load(value):
    db.execute("delete from ex"); db.execute("delete from tool")
    for row in value["manifest"]["examples"]:
        d = row["dialect"]; l = row["label"]["native"]
        db.execute("insert into ex values(?,?,?,?,?,?)", (d["artifactKind"],d["standard"],d["subset"],row["id"],l["en"],l["de"]))
    for app in value["manifest"]["apps"]:
        for tool in app.get("tools", []):
            if tool["id"] == "fill":
                l = tool["label"]["native"]
                db.execute("insert into tool values(?,?,?,?)", (app["id"],tool["id"],l["en"],l["de"]))
def resolve(variant, example):
    kind = "s.wfc." + variant
    a = db.execute("select en,de from ex where kind=? and standard='1' and subset='*' and id=?", (kind,example)).fetchall()
    b = db.execute("select en,de from tool where app=? and id='fill'", (kind+"@1/*#editor",)).fetchall()
    assert len(a) == len(b) == 1
    return {"example": dict(zip(("en","de"),a[0])), "fill": dict(zip(("en","de"),b[0]))}
load(fixture["descriptor"])
for row in fixture["queries"]: assert resolve(row["variant"], row["example"]) == row["expected"]
load(descriptor)
rows = [{"variant": e["variant"], "example": e["example"], "expected": resolve(e["variant"],e["example"])} for e in site["editors"]]
out = ticket / "🗑️generated" / "wfc-label-sqlite.json"
out.parent.mkdir(exist_ok=True)
out.write_text(json.dumps(rows,ensure_ascii=False))
print("SQLite fixture and", len(rows), "Pages editor selections:", out)

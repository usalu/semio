"""🚦️ Lists the rows of `assign.json` that are published with a style section in their report and not yet handed out (`handed.txt`) nor on hold (`hold.txt`), first by `order.txt`, then by publication: `python3 ready.py [--wait N]` waits until at least N are ready or nine minutes have passed."""
import json, pathlib, sys, time

HERE = pathlib.Path(__file__).resolve().parent
K = HERE.parent
CATALOG = K.parents[6] / "🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog"
rows = json.loads((K / "assign.json").read_text())
need = int(sys.argv[2]) if "--wait" in sys.argv else 0
end = time.time() + 540


def slugs(name):
    return (HERE / name).read_text().split() if (HERE / name).exists() else []


def published(row):
    order = slugs("order.txt")
    return (order.index(row["slug"]) if row["slug"] in order else len(order), (K / "reports" / f"{row['slug']}.md").stat().st_mtime)


def ready():
    handed = {*slugs("handed.txt"), *slugs("hold.txt")}
    for row in rows:
        report = K / "reports" / f"{row['slug']}.md"
        if row["slug"] not in handed and (CATALOG / row["folder"] / row["slug"] / "🔣️.json").exists() and report.exists() and "for the style modellers" in report.read_text().lower():
            yield row


while len(found := sorted(ready(), key=published)) < need and time.time() < end:
    time.sleep(15)
for row in found:
    print(row["row"], row["folder"], row["slug"], row["collection"])
print(len(found), "ready")

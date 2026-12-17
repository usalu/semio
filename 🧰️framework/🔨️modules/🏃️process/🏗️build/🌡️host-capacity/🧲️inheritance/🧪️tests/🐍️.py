"""🧲️ Independent model of the grant a nested process borrows: the live, whole grant of the nearest ancestor process, replayed over the language-agnostic fixture."""
import json,os
f=json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)),"🧫️fixtures","🔣️.json"),encoding="utf8"))
def inherited(c):
    rows=[g for g in c["ledger"] if "lentSinceMs" not in g and "nestedIn" not in g and not g.get("quiet") and "foreign" not in g and g["pid"] in c["ancestors"]]
    rows.sort(key=lambda g:(c["ancestors"].index(g["pid"]),-g["reservedMegabytes"],g["id"]))
    return rows[0]["id"] if rows else None
print(json.dumps({c["name"]:inherited(c) for c in f["cases"]},ensure_ascii=False))

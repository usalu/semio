"""🔁️ Second implementation of what a second renewal reserves once the first one has published."""
import json, pathlib, sys

table = json.loads((pathlib.Path(sys.argv[1]) / "looks-again.json").read_text(encoding="utf-8"))

def second(waits):
    published, captured, asked = False, 0, []
    def renew(stale_at_check):
        nonlocal published, captured
        reserved = [table["checkMegabytes"]]
        if stale_at_check:
            reserved.append(table["publicationMegabytes"])
        if not published:
            captured += 1
            published = True
        return reserved
    renew(True)
    asked = renew(waits == "growth")
    return {"asked": asked, "captured": captured}

print(json.dumps([second(case["waits"]) for case in table["cases"]]))

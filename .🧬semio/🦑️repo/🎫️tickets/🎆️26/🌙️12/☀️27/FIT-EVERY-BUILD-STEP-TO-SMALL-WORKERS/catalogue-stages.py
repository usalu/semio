"""🗜️ Makes the catalogue repair and its way back from the text that is on live now: `operation-catalogue-repair-stage` (old -> repaired) and `catalogue-back-stage` (repaired -> old). Run it again right before the landing. Writes only the two stages. Exit 0 when both are right and the repair is still needed."""
import hashlib, json, os, sys
R = os.path.expanduser("~/Documents/semio/"); H = os.path.expanduser("~/.local/share/semio/"); D = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⚙️operations/"; F = D + "🗜️runtime/🔣️.json"
sha = lambda data: hashlib.sha256(data).hexdigest()
old = open(R + F, "rb").read(); new = (json.dumps(json.loads(open(R + D + "🔣️catalog.json", encoding="utf8").read()), ensure_ascii=False, separators=(",", ":")) + "\n").encode()
if old == new: sys.exit("the frozen copy on live equals the authored catalogue already: nothing to repair, and no way back must be used")
def stage(name, title, base, text):
    root = H + name; os.makedirs(os.path.dirname(f"{root}/tree/{F}"), exist_ok=True); os.makedirs(root + "/base", exist_ok=True)
    open(f"{root}/tree/{F}", "wb").write(text); open(f"{root}/base/{sha(base)}", "wb").write(base)
    json.dump({"version": 1, "id": name, "lane": "agent", "title": title, "bases": {F: sha(base)}, "deletes": []}, open(root + "/stage.json", "w", encoding="utf8"), ensure_ascii=False, indent=1)
stage("operation-catalogue-repair-stage", "The frozen operation catalogue equals its authored catalogue again", old, new)
stage("catalogue-back-stage", "WAY BACK of operation-catalogue-repair-stage, only when the watch finds native work: the old frozen catalogue again", new, old)
print("live and way back", sha(old)[:12], "| repaired", sha(new)[:12])

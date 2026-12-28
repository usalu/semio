"""🧪️ Independent model of ./🔣️.json: a path row is probed unless the source is frozen, the same kind, path and fact were proven by an owner that held, and the path is neither installed nor behind a link; a probe compares the fact with a real temporary tree. Reads the fixture on stdin, prints per case the probe counts and the verdicts. Standard library only."""
import json
import os
import sys
import tempfile

d = json.load(sys.stdin)
out = []
with tempfile.TemporaryDirectory() as root:
    for path in d["tree"]["directories"]:
        os.makedirs(os.path.join(root, path))
    for path in d["tree"]["files"]:
        open(os.path.join(root, path), "w").close()
    for link, target in d["tree"]["links"]:
        os.symlink(os.path.join(root, target), os.path.join(root, link))
    links = [link for link, _ in d["tree"]["links"]]

    def holds(kind, path, fact):
        full = os.path.join(root, path)
        if kind == "exists":
            return os.path.exists(full) == fact
        return ("directory" if os.path.isdir(full) else "file") == fact

    for case in d["cases"]:
        proven, probed, held = set(), [], []
        for owner in case["owners"]:
            rows = d["rows"][owner.rstrip("2")]
            asked = [row for row in rows if not (case["frozen"] and tuple(row) in proven and "node_modules" not in row[1].split("/") and not any(row[1].startswith(link + "/") for link in links))]
            verdict = all(holds(*row) for row in asked)
            if verdict:
                proven.update(tuple(row) for row in rows)
            probed.append(len(asked))
            held.append(verdict)
        out.append({"probed": probed, "held": held})
print(json.dumps(out))

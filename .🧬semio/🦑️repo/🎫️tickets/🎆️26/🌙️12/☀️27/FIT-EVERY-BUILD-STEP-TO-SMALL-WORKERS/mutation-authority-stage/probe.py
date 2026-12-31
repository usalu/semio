"""🧪️ Copies a laid pair folder (block-sharing) and adds the one unrelated line of the worker measurement: an operation in the registered root of
puzzle 2d, in the one projection file of today's text or in that root's shard of the split (copied from the stage, the pair does not track it).
Usage: python3 -I probe.py <folder> <new folder>"""
import hashlib, json, os, subprocess, sys

source, target = sys.argv[1:3]
D = "🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/"
ROOT = "✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations"
assert not os.path.exists(target)
subprocess.run(["cp", "-cR", source, target], check=True)
old = os.path.join(target, D + "🔣️mutation-authority.json")
if os.path.isfile(old):
    path, data = old, json.load(open(old, encoding="utf-8"))
    domains = data["mutationDomainOwners"][ROOT]
else:
    shard = D + "🗂️mutation-authority/🧬️" + hashlib.sha256(ROOT.encode()).hexdigest()[:16] + ".json"
    stage = os.path.expanduser("~/.local/share/semio/mutation-authority-has-a-file-per-root-stage/tree/")
    path, data = os.path.join(target, shard), json.load(open(stage + shard, encoding="utf-8"))
    domains = data["mutationDomainOwners"]
next(iter(domains.values()))["🧪️probe"] = "probe-measurement"
open(path, "w", encoding="utf-8").write(json.dumps(data, ensure_ascii=False, indent=2) + "\n")
print(path)

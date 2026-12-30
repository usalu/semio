"""reassert-head.py: asks the hub's daemon to publish live's present text of a file again, so that an older held save can no longer replace it by age. Only for a file whose held save is already contained in live, or whose merge waits for a person. Without --write it only shows the request.

usage: python3 -I reassert-head.py [--write] <path>
"""
import hashlib
import json
import os
import subprocess
import sys
import time

os.chdir("/Users/ueli/Documents/semio")
path = sys.argv[-1]
hold = [row for row in json.load(open(".cache/f/boot/stale-holds.json"))["holds"] if row["path"] == path]
if len(hold) != 1:
    sys.exit("no single hold for this path: nothing to do")
live = hashlib.sha256(open(path, "rb").read()).hexdigest()
policy = json.load(open("🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🏛️authority/🧬️schema/🔣️.json"))["definitions"]["Policy"]["const"]
now = int(time.time() * 1000)
row = {"version": 1, "path": path, "sha256": live, "base": hold[0]["sha256"], "hlc": hold[0]["hlc"], "origin": hold[0]["hlc"][21:], "atMs": now}
print(json.dumps(row, ensure_ascii=False))
if "--write" in sys.argv:
    target = os.path.join(policy["directory"], f"{now}-settle{policy['suffix']}")
    hidden = os.path.join(policy["directory"], f".{now}-settle{policy['suffix']}")
    with open(hidden, "w", encoding="utf8") as file:
        file.write(json.dumps(row, ensure_ascii=False) + "\n")
    os.rename(hidden, target)
    print("requested", target)

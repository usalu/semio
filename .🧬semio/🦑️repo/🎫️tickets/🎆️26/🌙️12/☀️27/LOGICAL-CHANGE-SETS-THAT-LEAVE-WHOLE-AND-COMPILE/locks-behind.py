"""🔒️ Lists every Cargo.lock that contains a package and says whether it names the given dependencies. Lock paths come from the replica journals, so the tree is not searched.

usage: python3 -I locks-behind.py <package> <dependency> [<dependency> …]
"""
import glob
import json
import os
import re
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), *[".."] * 7))
os.chdir(ROOT)
package, wanted = sys.argv[1], sys.argv[2:]
paths = set()
for journal in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
    with open(journal, encoding="utf8", errors="replace") as lines:
        for line in lines:
            if '/Cargo.lock"' in line or '"Cargo.lock"' in line:
                try:
                    paths.add(json.loads(line)["path"])
                except (ValueError, KeyError):
                    continue
known = [path for path in sorted(paths) if os.path.exists(path) and "/🎫️tickets/" not in path]
behind, current = [], []
for path in known:
    for block in open(path, encoding="utf8", errors="replace").read().split("[[package]]")[1:]:
        if f'name = "{package}"' in block:
            named = re.findall(r'^ "([^" ]+)', block, re.M)
            missing = [name for name in wanted if name not in named]
            (behind if missing else current).append((path, missing))
print(f"{len(known)} locks known, {len(behind) + len(current)} contain {package}: {len(current)} current, {len(behind)} behind")
for path, missing in behind:
    print("behind", path, "lacks", ", ".join(missing))

"""🧵 Proves a merge of a candidate with the catalog file of this moment: `merged.py <merged> <candidate> <live>` exits 0 when the merged document holds `representations`, `volumes` and `poses` of the candidate and every other member of the live asset."""
import json
import sys

merged, candidate, live = (json.load(open(path, encoding="utf8"))["asset"] for path in sys.argv[1:4])
MINE = {"representations", "volumes", "poses"}
bad = [key for key in set(merged) | set(candidate) | set(live) if merged.get(key) != (candidate if key in MINE else live).get(key)]
print("merge differs at: " + ", ".join(sorted(bad)) if bad else "merge holds candidate drawings and live rest")
sys.exit(1 if bad else 0)

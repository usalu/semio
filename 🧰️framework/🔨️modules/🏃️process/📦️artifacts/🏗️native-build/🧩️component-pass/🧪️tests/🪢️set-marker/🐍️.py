"""Independent Python model of the set marker of a native build: the set is the first 32 hexadecimal digits of the SHA-256 of the compact JSON of the passes ordered by id, each as [id, profile, target, sorted package names]."""
import hashlib
import json
import sys

corpus = json.load(open(sys.argv[1]))
out = []
for row in corpus["cases"]:
    passes = sorted(([p["id"], p["profile"], p["target"], sorted(k["name"] for k in p["packages"])] for p in row["plan"]["passes"]), key=lambda p: p[0])
    digest = hashlib.sha256(json.dumps(passes, separators=(",", ":"), ensure_ascii=False).encode("utf-8")).hexdigest()[:32]
    out.append({"version": 1, "set": digest, "startedMs": row["startedMs"]})
print(json.dumps(out))

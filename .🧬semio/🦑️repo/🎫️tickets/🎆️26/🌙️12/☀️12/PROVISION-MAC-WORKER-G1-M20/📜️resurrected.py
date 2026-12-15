"""🪦 Lists the paths g1-m20 published as plain puts over a fleet delete and tells stale copies (content committed before) from local work, comparing each with the checkout now."""
import glob, hashlib, json, os, subprocess, sys
worktree = "/Users/ueli/Documents/semio"
ticket = sys.argv[1]
generated = os.path.join(ticket, "🗑️generated")
fleet = {}
for line in open(os.path.join(generated, "fleet-manifest.tsv")):
    hexpath, hlc, kind, digest = (line.rstrip("\n").split("\t") + [""])[:4]
    if kind == "delete": fleet[bytes.fromhex(hexpath).decode("utf-8", "surrogateescape")] = hlc
events = [json.loads(line) for file in sorted(glob.glob("/Volumes/semio-store/v1/origins/g1-m20/segments/[0-9]*.jsonl")) for line in open(file)]
latest = {}
for event in events: latest[event["path"]] = event
resurrected = [e for e in events if e["operation"] == "put" and not e.get("base") and not e.get("reassert") and e["path"] in fleet]
committed = set(open(os.path.join(generated, "committed-blobs.txt")).read().split())
rows = []
for event in resurrected:
    target = os.path.join(worktree, event["path"])
    data = open(target, "rb").read() if os.path.isfile(target) else None
    blob = subprocess.run(["git", "hash-object", "--no-filters", "--stdin"], input=data, capture_output=True, check=True).stdout.decode().strip() if data is not None else None
    rows.append({"path": event["path"], "published": event["sha256"], "deletedAt": fleet[event["path"]], "checkout": hashlib.sha256(data).hexdigest() if data is not None else None,
                 "stillHead": latest[event["path"]]["hlc"] == event["hlc"], "committedBefore": blob in committed})
json.dump(rows, open(os.path.join(generated, "resurrected.json"), "w"), ensure_ascii=False, indent=1)
print("resurrected", len(rows), "stale-copies", sum(r["committedBefore"] for r in rows), "unknown-content", sum(not r["committedBefore"] for r in rows), "checkout-equals-published", sum(r["checkout"] == r["published"] for r in rows))
for r in rows:
    if not r["committedBefore"]: print("  local?", r["path"])

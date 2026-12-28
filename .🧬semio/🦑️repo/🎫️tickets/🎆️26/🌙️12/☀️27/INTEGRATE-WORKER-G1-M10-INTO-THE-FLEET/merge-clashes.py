"""🔀️ Merges every clash of a classify.ts result three-way (applied base, local bytes, journal head) into a folder outside the worktree and writes a verdict per path. It never writes the worktree. Usage: merge-clashes.py <rows.jsonl> <local tree> <out folder>."""
import collections, hashlib, json, os, subprocess, sys
rows, tree, out = sys.argv[1:4]
blobs = "/Volumes/semio-store/v1/blobs"
def blob(sha):
    try:
        with open(f"{blobs}/{sha[:2]}/{sha}", "rb") as data: content = data.read()
    except OSError: return None
    return content if hashlib.sha256(content).hexdigest() == sha else None
def save(kind, path, content):
    goal = os.path.join(out, kind, path)
    os.makedirs(os.path.dirname(goal), exist_ok=True)
    with open(goal, "wb") as data: data.write(content)
    return goal
verdicts = []
for line in open(rows):
    row = json.loads(line)
    if not row["class"].startswith("clash"): continue
    path = row["path"]
    try:
        with open(os.path.join(tree, path), "rb") as data: local = data.read()
    except OSError: local = None
    if local is None or hashlib.sha256(local).hexdigest() != row["local"]:
        verdicts.append({**row, "verdict": "local-moved"}); continue
    head = blob(row["head"]) if row["head"] else None
    base = blob(row["base"]) if row["base"] else b"" 
    save("local", path, local)
    if head is not None: save("head", path, head)
    if base is not None: save("base", path, base)
    if row["class"] == "clash-known-old": verdict, merged = "take-head", head
    elif head is None: verdict, merged = "head-missing" if row["head"] else "remote-delete", None
    elif base is None: verdict, merged = "base-missing", None
    elif b"\0" in local[:8192] or b"\0" in head[:8192]: verdict, merged = "binary", None
    else:
        run = subprocess.run(["git", "merge-file", "-p", "--diff3", "-L", "local", "-L", "base", "-L", "head", *(os.path.join(out, kind, path) for kind in ("local", "base", "head"))], capture_output=True)
        verdict = "clean" if run.returncode == 0 else f"conflict"
        merged = run.stdout
        row["hunks"] = run.returncode
        if verdict == "clean" and merged == head: verdict = "equals-head"
        elif verdict == "clean" and merged == local: verdict = "equals-local"
    if merged is not None: save("conflict" if verdict == "conflict" else "merged", path, merged)
    verdicts.append({**row, "verdict": verdict})
with open(os.path.join(out, "verdicts.jsonl"), "w") as data:
    for verdict in verdicts: data.write(json.dumps(verdict, ensure_ascii=False) + "\n")
print(collections.Counter(v["verdict"] for v in verdicts))
for v in sorted(verdicts, key=lambda v: v["path"]):
    if v["verdict"] not in ("clean", "equals-head", "equals-local", "take-head"): print(v["verdict"], v.get("hunks", ""), v["origin"], v["size"], v["path"])

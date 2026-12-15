"""🪦 Restores the fleet's deletes that g1-m20 undid: removes each resurrected file whose checkout still holds exactly the content g1-m20 published (all of them are kept in the preserved copy)."""
import hashlib, json, os, sys
worktree = "/Users/ueli/Documents/semio"
rows = json.load(open(os.path.join(sys.argv[1], "🗑️generated", "resurrected.json")))
removed = kept = 0
for row in rows:
    target = os.path.join(worktree, row["path"])
    if not os.path.isfile(target): continue
    if hashlib.sha256(open(target, "rb").read()).hexdigest() != row["published"]: kept += 1; print("changed since publish, kept:", row["path"]); continue
    os.remove(target); removed += 1
    directory = os.path.dirname(target)
    while directory != worktree and not os.listdir(directory): os.rmdir(directory); directory = os.path.dirname(directory)
print("removed", removed, "kept", kept)

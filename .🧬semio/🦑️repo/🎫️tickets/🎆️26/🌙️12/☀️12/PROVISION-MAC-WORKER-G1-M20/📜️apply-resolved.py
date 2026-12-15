"""✅ Writes each `🗑️generated/conflicts/<nn>/resolved` over its checkout file when the checkout still holds the kit's `fleet` bytes (or already the resolution), so a fleet edit that landed meanwhile is never overwritten; refuses a resolution that still carries conflict markers. Arguments: the ticket folder, then the kit numbers."""
import hashlib, os, sys

worktree = "/Users/ueli/Documents/semio"
kits = os.path.join(sys.argv[1], "🗑️generated", "conflicts")
for number in sys.argv[2:]:
    folder = os.path.join(kits, number)
    path = open(os.path.join(folder, "path.txt")).read().strip()
    target, resolved, fleet = os.path.join(worktree, path), open(os.path.join(folder, "resolved"), "rb").read(), open(os.path.join(folder, "fleet"), "rb").read()
    if any(marker in resolved for marker in (b"\n<<<<<<< ", b"\n>>>>>>> ", b"\n||||||| ")): print("markers", number, path); continue
    now = open(target, "rb").read()
    if now == resolved: print("already", number); continue
    if now != fleet: print("moved", number, path); continue
    temp = target + ".reconcile-tmp"; open(temp, "wb").write(resolved); os.chmod(temp, os.stat(target).st_mode); os.replace(temp, target)
    print("written", number, hashlib.sha256(resolved).hexdigest()[:12])

import os, sys
root = "/Users/ueli/Documents/semio"
T = os.path.join(root, ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION")
out = []
for dp, dn, fn in os.walk(T):
    for f in fn + dn:
        p = os.path.join(dp, f)
        rel = os.path.relpath(p, root)
        if len(rel) > 256 or len(rel.encode()) > 256:
            out.append((len(rel), len(rel.encode()), rel, os.path.isdir(p)))
out.sort(reverse=True)
for c, b, r, d in out:
    print(f"{c}\t{b}\t{'D' if d else 'F'}\t{r}")
print("TOTAL", len(out), file=sys.stderr)

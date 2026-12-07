import sys
H="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H403/"
L=[l for l in open(H+"queue.txt").read().splitlines() if l.strip()]
info={l.split()[0]:l for l in L}
seeds=sys.argv[2:];need=set()
def add(i):
    if i in need or i not in info:return
    need.add(i);f=info[i].split()
    for a in (f[2].split(",") if len(f)>2 else []):add(a)
for s in seeds:add(s)
out=[l for l in L if l.split()[0] in need]
open(sys.argv[1],"w").write("\n".join(out)+"\n");print(len(out))

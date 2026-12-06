import sys,os
Q="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H403/queue.txt"
rows=[l.split() for l in open(Q) if l.strip() and not l.startswith("#")]
pat=sys.argv[1:]
for i,r in enumerate(rows):
    root=r[1]
    t=os.path.join(root,"tree")
    if not os.path.isdir(t):
        continue
    for dp,dn,fn in os.walk(t):
        for f in fn:
            p=os.path.join(dp,f)
            if all(x in p for x in pat):
                print(i,r[0],p[len(t)+1:][-120:],"after",r[2] if len(r)>2 else "")

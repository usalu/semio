import sys,os,json
T=sys.argv[1]
q=[l.split() for l in open(T+"/🧰️scripts/H403/queue.txt") if l.strip()]
want=set(sys.argv[2:])
for parts in q:
    name,path=parts[0],parts[1]
    tree=next((c for c in (path+"/tree",path+"/stage/tree") if os.path.isdir(c)),None)
    if not tree: continue
    for k in want:
        if os.path.exists(os.path.join(tree,k)): print(k[-60:],name,tree)

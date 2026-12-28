"""Numbers of one `manifest.tsv` of worker-unpublished-compare.py: files and MB per class and state, own work by area, and what was only named. Argument: the destination folder."""
import sys,collections
r=[l.split("\t") for l in open(sys.argv[1]+"/manifest.tsv",encoding="utf-8").read().split("\n")[1:] if l]
n,b=collections.Counter(),collections.Counter()
for x in r: n[(x[5],x[6])]+=1;b[(x[5],x[6])]+=int(x[2])
print(len(r),"files");[print(f"{k:7} {b[c]/1e6:9.2f} MB  {c[0]} | {c[1]}") for c,k in n.most_common()]
own=[x for x in r if x[6]=="saved"];print("own work",len(own),collections.Counter("/".join(x[0].split("/")[:6]) for x in own).most_common(25))
print("named only",[(x[0][-90:],x[2],x[6]) for x in r if x[6].startswith(("secret","too","refused"))][:40])

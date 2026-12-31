"""🪟️ Middle publish per machine in given windows of today, from rounds-evening.tsv. A pass counts for the window in which it ENDED, so in short windows the first one began before it. Machines with under three passes are shown in brackets; passes under 1 s (outages of the store) are left out.
Usage: python3 -I publish-windows.py HH:MM-HH:MM [HH:MM-HH:MM …]"""
import collections,os,sys,time
F=os.path.dirname(os.path.abspath(__file__))+"/rounds-evening.tsv";M=["m03","m07","m10","m15","m18","m21"];med=lambda v:sorted(v)[len(v)//2];D=time.strftime("%d ")
print("window        "+"".join(f"{m:>12}" for m in M)+"   (seconds x passes)")
for w in sys.argv[1:]:
    a,b=w.split("-");G=collections.defaultdict(list)
    for l in open(F):
        x=l.split("\t")
        if D+a<=x[0][:8]<D+b and float(x[3])>1:G[x[1]].append(float(x[3]))
    print(f"{w:14}"+"".join(f"{(f'{med(G[m]):.0f} x{len(G[m])}' if len(G[m])>2 else f'({med(G[m]):.0f} x{len(G[m])})' if G[m] else '-'):>12}" for m in M))

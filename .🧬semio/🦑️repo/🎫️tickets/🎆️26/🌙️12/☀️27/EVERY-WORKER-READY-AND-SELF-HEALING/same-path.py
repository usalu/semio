"""👯️ Which unsent paths exist on two or more Macs with different texts, from the records of secure-unsent.py (`own-texts-record/<Mac>.tsv`), written since <dd.mm.yyyy>. Writes path, then Mac, sum and time of each. Usage: same-path.py <since> <out .tsv>"""
import collections,glob,hashlib,os,sys
R=os.path.expanduser("~/.local/share/semio/own-texts-record/");S=R.replace("record","secured");L="/Users/ueli/Documents/semio/";k=lambda t:t[6:10]+t[3:5]+t[:2];since=k(sys.argv[1]);P=collections.defaultdict(dict);bad=0
for f in sorted(glob.glob(R+"g1-m??.tsv")):
    m=os.path.basename(f)[:6]
    for l in open(f,encoding="utf8"):
        p,s,t,_,st=l.rstrip("\n").split("\t")
        if st.startswith("secured") and k(t)>=since:
            try:ok=hashlib.sha256(open(S+m+"/"+s,"rb").read()).hexdigest()==s
            except OSError:ok=False
            bad+=not ok;P[p][m]=(s,t)
D={p:v for p,v in P.items() if len({x[0] for x in v.values()})>1}
with open(sys.argv[2],"w",encoding="utf8") as o:
    for p,v in sorted(D.items()):o.write(p+"\t"+" | ".join(f"{m} {s} {t}" for m,(s,t) in sorted(v.items()))+"\n")
print(len(P),"unsent paths,",len(D),"with different texts on several Macs,",sum(len(v)>1 for v in P.values())-len(D),"with the same text; copies not whole:",bad,"|",dict(collections.Counter(m for v in D.values() for m in v)),"| on live already:",sum(os.path.exists(L+p) for p in D))

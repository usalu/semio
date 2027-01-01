#!/usr/bin/env python3
"""📊️ where-asked.py <scratch folder of where-asked-trial.py> [seconds, 90]: questions a minute by kind, file and place in the program."""
import collections,glob,os,re,sys
K=["open","stat","list","change"];F=int(sys.argv[2]) if len(sys.argv)>2 else 90
def place(text):
    out=[]
    for f in text.split():
        names=[];i=0
        for m in re.finditer(r"(?<![0-9])([1-9][0-9]?)_?(?=[A-Za-z_])",f):
            if m.start()<i:continue
            w=f[m.end():m.end()+int(m[1])]
            if len(w)==int(m[1]) and re.fullmatch(r"[A-Za-z_][A-Za-z0-9_]*",w):names.append(w);i=m.end()+len(w)
        if any("semio" in n for n in names):
            names=[n.replace("semio_framework_replica_","").replace("semio_framework_","") for n in names]
            if names[-1]!=(out[-1] if out else None):out.append("::".join(names[-2:]))
    return " < ".join(out[:3]) or "?"
def file(p):
    p=re.sub(r"[0-9a-f]{64}","<sum>",p);p=re.sub(r"scratch-[a-z0-9-]+","<Mac>",p);p=re.sub(r"[0-9]{12}\\.jsonl","<n>.jsonl",p);p=re.sub(r"/blobs/[0-9a-f]{2}","/blobs/<2>",p);return re.sub(r"[0-9]{5,}[0-9_-]*","<n>",p)
for t in sorted(glob.glob(sys.argv[1]+"/* *.tsv"),key=lambda p:("rest" not in p,p)):
    c=collections.Counter();n=collections.Counter()
    for l in open(t,errors="replace"):
        x=l.rstrip("\n").split("\t")
        if len(x)==3 and x[0].isdigit():c[(K[int(x[0])],file(x[1]),place(x[2]))]+=1;n[K[int(x[0])]]+=1
    print(f"\n## {os.path.basename(t)[:-4]}: {round(sum(c.values())*60/F)} a minute ("+", ".join(f"{k} {round(v*60/F)}" for k,v in n.most_common())+")\n| a minute | kind | file | place |\n|---|---|---|---|")
    for (k,f,p),v in c.most_common(16):print(f"| {round(v*60/F)} | {k} | {f} | {p} |")

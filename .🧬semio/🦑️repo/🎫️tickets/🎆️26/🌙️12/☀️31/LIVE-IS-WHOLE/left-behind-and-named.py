"""🧷️ Which of the files left behind on the Macs does a text on live name already? Looks in the texts on live in the file's own folder and up to four folders above it for the path as seen from there (in quotes), and for Rust `mod <name>;` beside it. Resolves what it finds, so a like-named file elsewhere does not count. Reads only. Writes 🗑️generated/left-behind-named.json. Usage, from the checkout root: python3 -I left-behind-and-named.py <json of new-files-left-behind.py>"""
import glob,json,os,re,sys
D=os.path.dirname(os.path.abspath(__file__));O=json.load(open(sys.argv[1],encoding="utf8"));C={};out={}
def texts(d):
    if d not in C:C[d]=[(f,open(f,encoding="utf8",errors="replace").read()) for f in (d+"/"+n for n in (os.listdir(d) if os.path.isdir(d) else [])) if f.endswith((".rs",".ts",".tsx",".mjs",".js",".toml",".json",".py")) and os.path.isfile(f) and os.path.getsize(f)<3_000_000]
    return C[d]
for m,l in O.items():
    for t,n,p in l:
        if os.path.lexists(p) or re.match(r"^\.[0-9a-f]{6,}",os.path.basename(p)):continue
        hit=[];d=os.path.dirname(p);rust=p.endswith(".rs") and re.sub(r"\W","",os.path.basename(p)[:-3])
        for _ in range(5):
            rel=os.path.relpath(p,d)
            hit+=[f for f,x in texts(d) if any(q+s+rel+q in x for q in "\"'`" for s in("","./"))]
            for sub in {os.path.join(d,s) for s in (os.listdir(d) if os.path.isdir(d) and len(hit)==0 else []) if os.path.isdir(os.path.join(d,s))}:
                r=os.path.relpath(p,sub);hit+=[f for f,x in texts(sub) if any(q+r+q in x for q in "\"'`")]
            if rust and d==os.path.dirname(p):hit+=[f for f,x in texts(d) if f.endswith(".rs") and re.search(rf"^\s*(pub(\([^)]*\))? )?mod {re.escape(rust)};",x,re.M)]
            d=os.path.dirname(d)
            if not d or d.count("/")<1:break
        if hit:out.setdefault(m,[]).append((t,n,p,sorted(set(hit))[:3]))
json.dump(out,open(D+"/🗑️generated/left-behind-named.json","w",encoding="utf8"),ensure_ascii=False,indent=0)
for m,l in out.items():
    print("##",m,len(l))
    for t,n,p,h in l:print("  ",t,n,p[-105:],"<-",h[0][-70:])

"""📦️ Every changed manifest (`Cargo.toml`, `package.json`) that lies unsent on a Mac, from the records of secure-unsent.py: the lines it has and live lacks, the lines live has and it lacks, and for each name or path it adds whether a source of live beside it already uses the crate (then live cannot compile without that line). Newest text of each Mac; no Mac is asked. Usage: changed-manifests.py <since dd.mm.yyyy> <out .tsv>"""
import collections,glob,os,re,sys
R=os.path.expanduser("~/.local/share/semio/own-texts-record/");S=R.replace("record","secured");L="/Users/ueli/Documents/semio/";k=lambda t:t[6:10]+t[3:5]+t[:2]+t[11:];since=k(sys.argv[1]+" 00:00:00");B={}
for f in sorted(glob.glob(R+"g1-m??.tsv")):
    m=os.path.basename(f)[:6]
    for l in open(f,encoding="utf8"):
        p,s,t,_,st=l.rstrip("\n").split("\t")
        if st.startswith("secured") and p.endswith(("Cargo.toml","package.json")) and "/🎫️tickets/" not in p and k(t)>=since and os.path.isfile(L+p) and (m,p) not in B or (m,p) in B and st.startswith("secured") and k(t)>k(B[m,p][1]):B[m,p]=(s,t)
lines=lambda f:[x.strip() for x in open(f,encoding="utf8",errors="replace") if len(x.strip())>2];out=open(sys.argv[2],"w",encoding="utf8");n=collections.Counter();hot=[]
for (m,p),(s,t) in sorted(B.items(),key=lambda x:(x[0][1],x[0][0])):
    O,N=lines(S+m+"/"+s),lines(L+p);add=[x for x in O if x not in set(N)];less=[x for x in N if x not in set(O)]
    if not add:n["has nothing live lacks"]+=1;continue
    n["has lines live lacks"]+=1;src="";d=os.path.dirname(L+p)
    for g in glob.glob(d+"/*.rs")+glob.glob(d+"/src/*.rs")+[os.path.normpath(d+"/"+q) for q in re.findall(r'^path\s*=\s*"([^"]+\.rs)"',"\n".join(O),re.M)]:
        if os.path.isfile(g):src+=open(g,encoding="utf8",errors="replace").read()
    used=sorted({c for x in add for c in re.findall(r'^"?([A-Za-z0-9_-]+)"?(?:\.workspace\s*=|\s*=\s*(?:\{|"\d))',x) if re.search(r"\b"+c.replace("-","_")+r"\b",src) and not any(re.match(r'"?'+re.escape(c)+r'"?(\.workspace)?\s*=',y) for y in N)})
    out.write("\t".join((m,p,s,t,str(len(add)),str(len(less)),",".join(used)," ¦ ".join(add)[:900]))+"\n")
    if used:hot.append((m,p,t,used))
print(len(B),"unsent changed manifests;",dict(n),"| a crate live's own source uses already:",len(hot))
for m,p,t,u in hot:print("  NEEDED",m,t[11:16],", ".join(u),"<-",p[-90:])

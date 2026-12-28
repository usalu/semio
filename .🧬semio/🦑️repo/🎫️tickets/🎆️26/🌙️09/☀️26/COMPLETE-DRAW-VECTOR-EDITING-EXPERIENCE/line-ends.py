"""↩️ Records the line ends of all source files (`record`), reports files whose line ends changed or became mixed since then (`compare`), or writes the recorded kind back into exactly those files (`repair`)."""
import sys,os,json
R=("🧰️framework","✏️s/🔌️plugins/🖍️draw"); X=(".rs",".ts",".tsx",".json",".toml",".sql",".proto",".graphql",".mjs"); S="/private/tmp/claude-501/s/246139639898/scratchpad/line-ends.json"
def kind(b): c=b.count(b"\r\n"); n=b.count(b"\n")-c; return "mixed" if c and n else "crlf" if c else "lf"
def files():
    for r in R:
        for d,ds,fs in os.walk(r):
            ds[:]=[x for x in ds if x not in("node_modules","target")]
            yield from(os.path.join(d,f) for f in fs if f.endswith(X))
mode=sys.argv[1]; now={p:kind(open(p,"rb").read()) for p in files()}
if mode=="record": json.dump(now,open(S,"w")); print({k:sum(v==k for v in now.values()) for k in("lf","crlf","mixed")})
else:
    old=json.load(open(S)); bad=[(p,old[p],k) for p,k in now.items() if p in old and old[p]!=k and old[p]!="mixed"]
    for p,a,b in bad:
        print(a,"->",b,p)
        if mode=="repair": t=open(p,"rb").read().replace(b"\r\n",b"\n"); open(p,"wb").write(t.replace(b"\n",b"\r\n") if a=="crlf" else t)
    print(len(bad),"changed")

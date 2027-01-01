#!/usr/bin/env python3
"""📇️ register-rows.py <tsv with a path in the last column>, from the checkout root: does the hub's own register (`.cache/f/state.ckp`, reading only) hold a living row of each path? Without one a deletion on the hub's disk never leaves. Layout: a list of columns (name, length) of 32 bytes each from byte 96, then the columns without gaps (`📇️book` of the replica)."""
import array,collections,os,struct,sys
B=open(".cache/f/state.ckp","rb").read();assert B[:8]==b"SEMIOSNP"
D=[];i=96
while B[i:i+1].isalpha():D.append((B[i:i+24].split(b"\0")[0].decode(),struct.unpack("<Q",B[i+24:i+32])[0]));i+=32
O={};at=i
for n,l in D:O[n]=(at,l);at+=l
assert at==len(B),"the layout is another one"
col=lambda n:B[O[n][0]:O[n][0]+O[n][1]]
S=array.array("d",col("book.starts"));L=array.array("H",col("book.lengths"));P=col("book.pages");F=col("files.flags");W={l.rstrip("\n").split("\t")[-1].encode() for l in open(sys.argv[1],encoding="utf8") if not l.startswith("#") and "\t" in l}-{b"path"};LW={len(w) for w in W};ids={}
for i in range(min(len(S),len(F))):
    if L[i] in LW:
        a=int(S[i]);k=P[a:a+L[i]]
        if k in W:ids[k]=i
def state(f):return "no row" if f is None or not f&1 else {1:"living put",2:"deleted"}.get(f>>1&3,"link")
out=[(state(F[ids[w]]) if w in ids else "path unknown",w.decode()) for w in sorted(W)]
print("paths",len(out),dict(collections.Counter(s for s,_ in out)));g=collections.Counter((s,"d/" if p.startswith("d/") else "tickets" if p.startswith(".🧬semio/") else "hub eurocode" if "📗️eurocode" in p and p.startswith("🌎") else "norm" if "📕️norm" in p else "other") for s,p in out)
for k,v in sorted(g.items()):print("  ",v,*k)
open(os.path.dirname(os.path.abspath(__file__))+"/register-rows.tsv","w",encoding="utf8").write("the hub's register says\tpath\n"+"".join(f"{s}\t{p}\n" for s,p in out))

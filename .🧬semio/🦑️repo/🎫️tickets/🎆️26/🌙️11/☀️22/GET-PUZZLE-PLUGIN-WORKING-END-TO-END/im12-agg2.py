# 🔬 Callee breakdown below a named frame: prints which direct child (and grandchild) frames the samples inside it sit in.
import re,sys,collections
text=open(sys.argv[1],encoding="utf-8",errors="replace").read()
target=sys.argv[2];depth=int(sys.argv[3]) if len(sys.argv)>3 else 1;skip=sys.argv[4].split(",") if len(sys.argv)>4 else []
def strip_generics(n):
    out=[];depth=0
    for ch in n:
        if ch=="<": depth+=1
        elif ch==">":
            depth=max(depth-1,0)
        elif depth==0: out.append(ch)
    r="".join(out).replace("::::","::").strip()
    return r[-90:] if len(r.strip(":"))>2 else n[-70:]
def name(line):
    n=line.split(" ",1)[1] if " " in line else line;n=n.rsplit(" @ ",1)[0]
    return strip_generics(n)
c=collections.Counter();total=0;samples=text.split("=== sample\n")[1:]
for s in samples:
    frames=[name(l) for l in s.split("\n") if re.match(r"#\d+",l)][::-1]
    idx=[i for i,f in enumerate(frames) if target in f]
    if not idx: continue
    total+=1;i=idx[-1]
    below=[f for f in frames[i+1:] if not any(k and k in f for k in skip)]
    c[" > ".join(below[:depth]) or "(leaf)"]+=1
print("samples with",target,total,"of",len(samples))
for k,v in c.most_common(25): print(f"{v*100//max(total,1):3d}% {k}")

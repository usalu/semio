# 🔬 Aggregates gdb stack samples: self (leaf) and inclusive shares per function.
import re,sys,collections
text=open(sys.argv[1],encoding="utf-8",errors="replace").read()
samples=[s for s in text.split("=== sample\n")[1:]]
leaf=collections.Counter();incl=collections.Counter()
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
    n=line.split(" ",1)[1] if " " in line else line
    n=n.rsplit(" @ ",1)[0]
    return strip_generics(n)
for s in samples:
    frames=[name(l) for l in s.split("\n") if re.match(r"#\d+",l)]
    if not frames: continue
    leaf[frames[0]]+=1
    for f in set(frames): incl[f]+=1
n=len(samples);print("samples",n)
print("--- self");[print(f"{c*100//n:3d}% {f}") for f,c in leaf.most_common(int(sys.argv[2]) if len(sys.argv)>2 else 25)]
print("--- inclusive");[print(f"{c*100//n:3d}% {f}") for f,c in incl.most_common(int(sys.argv[3]) if len(sys.argv)>3 else 60)]

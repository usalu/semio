import re,sys,io,os
root=sys.argv[1]
n=0
for d,_,fs in os.walk(root):
    if "target" in d.split(os.sep): continue
    for f in fs:
        if not f.endswith(".rs"): continue
        p=os.path.join(d,f)
        s=open(p,encoding="utf8",newline="").read()
        if "FemSupport" not in s: continue
        out=[]
        ch=False
        for line in s.split("\n"):
            if "FemSupport {" in line and "pub struct" not in line and "impl" not in line and "face:" not in line:
                new=re.sub(r"(spring(?:: (?:Default::default\(\)|FemSupportSpring \{[^}]*\}|[a-z_]+))?)(\s*\})",lambda m:m.group(1)+", face: Default::default()"+m.group(2) if m.group(1).startswith("spring") else m.group(0),line)
                if new!=line: ch=True; n+=1
                line=new
            out.append(line)
        if ch:
            open(p,"w",encoding="utf8",newline="").write("\n".join(out))
            print(p)
print(n)

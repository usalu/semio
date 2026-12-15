import os,re,sys
root=sys.argv[1];write="--write" in sys.argv;total=0
for d,_,fs in os.walk(root):
    if "/target" in d or "node_modules" in d: continue
    for f in fs:
        if not f.endswith(".rs"): continue
        p=os.path.join(d,f);lines=open(p,encoding="utf-8").read().split("\n");n=0
        for i in range(1,len(lines)):
            v=lines[i].strip()
            if not(v.startswith("#[value(") and "deny_unknown_fields" in v): continue
            j=i-1
            while j>=0 and lines[j].strip().startswith("#[") and not re.search(r"serde\(",lines[j]): j-=1
            if j<0 or not lines[j].strip().startswith("#[") : continue
            s=lines[j]
            if "deny_unknown_fields" in s: continue
            m=re.search(r"serde\(([^()]*)\)\)\]\s*$",s) or re.search(r"serde\(([^()]*)\)\]\s*$",s)
            if not m or "derive(" in s: continue
            lines[j]=s[:m.end(1)]+", deny_unknown_fields"+s[m.end(1):];n+=1
        if n:
            total+=n;print(n,p)
            if write: open(p,"w",encoding="utf-8").write("\n".join(lines))
print("total",total)

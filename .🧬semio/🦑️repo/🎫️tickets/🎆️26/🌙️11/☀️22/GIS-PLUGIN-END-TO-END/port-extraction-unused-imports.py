import re,sys
fix="--fix" in sys.argv
for p in [a for a in sys.argv[1:] if a!="--fix"]:
    s=open(p).read();out=[];changed=False
    body=s
    def used(n,text):return len(re.findall(r'(?<![\w$])(?<![^.]\.)'+re.escape(n)+r'(?![A-Za-z0-9_$])',text))>1
    lines=s.split("\n")
    for i,l in enumerate(lines):
        m=re.match(r'^(\s*import\s*)(type\s+)?(?:([A-Za-z_$][\w$]*)\s*,?\s*)?(?:\*\s*as\s+([A-Za-z_$][\w$]*)|\{([^}]*)\})?\s*(from\s*"[^"]+"(?:\s*with\s*\{[^}]*\})?;?)\s*$',l)
        if not m or m.group(2):continue
        default,ns,names,tail=m.group(3),m.group(4),m.group(5),m.group(6)
        rest="\n".join(lines[:i]+lines[i+1:])
        keepd=default if default and used(default,rest+" "+default) and len(re.findall(r'(?<![\w$])(?<![^.]\.)'+re.escape(default)+r'(?![A-Za-z0-9_$])',rest))>0 else None
        def usedn(n):return len(re.findall(r'(?<![\w$])(?<![^.]\.)'+re.escape(n)+r'(?![A-Za-z0-9_$])',rest))>0
        keepns=ns if ns and usedn(ns) else None
        keepnames=None
        if names is not None:
            items=[x.strip() for x in names.split(",") if x.strip()]
            kept=[x for x in items if x.startswith("type ") or usedn(re.split(r'\s+as\s+',x)[-1])]
            keepnames=kept
        dropped=[]
        if default and not keepd:dropped.append(default)
        if ns and not keepns:dropped.append(ns)
        if names is not None:dropped+=[x for x in items if x not in keepnames]
        if not dropped:continue
        print(p,i+1,"unused:",", ".join(dropped))
        if fix:
            parts=[]
            if keepd:parts.append(keepd)
            if keepns:parts.append("* as "+keepns)
            if keepnames:parts.append("{"+",".join(keepnames)+"}")
            lines[i]="" if not parts else m.group(1)+", ".join(parts)+" "+tail if False else ("" if not parts else m.group(1)+", ".join(parts)+" "+tail)
            changed=True
    if fix and changed:open(p,"w").write("\n".join(lines))

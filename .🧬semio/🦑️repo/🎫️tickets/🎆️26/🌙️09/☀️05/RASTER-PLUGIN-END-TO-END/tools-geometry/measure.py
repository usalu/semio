import re,os,sys
root=sys.argv[1]; seen={}
def walk(path, is_root=False):
    path=os.path.normpath(path)
    if path in seen or not os.path.exists(path): return
    text=open(path,encoding='utf8').read(); seen[path]=len(text.encode())
    base=os.path.dirname(path)
    lines=text.split('\n'); cfg_test=False; stack=[]
    pending=None
    for i,line in enumerate(lines):
        s=line.strip()
        m=re.search(r'#\[path\s*=\s*"([^"]+)"\]',s)
        if m:
            prev=' '.join(lines[max(0,i-2):i+1])
            if 'cfg(test)' in prev: continue
            inline=[n for n,ind in stack if ind < len(line)-len(line.lstrip())]
            d=base
            walk(os.path.join(d,m.group(1)))
        mm=re.match(r'(pub(\([^)]*\))?\s+)?mod\s+(\w+)\s*\{',s)
        if mm: stack.append((mm.group(3),len(line)-len(line.lstrip())))
walk(root)
print("files",len(seen),"bytes",sum(seen.values()))
for p,n in sorted(seen.items(),key=lambda x:-x[1])[:6]: print(n,os.path.relpath(p,os.path.dirname(root)))

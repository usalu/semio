"""📦️ Follows the members and path dependencies of the framework and root Cargo workspaces and lists every Cargo.toml that is not on live, with the manifest that names it. Usage: python3 -I cargo-gaps.py"""
import os,re,sys
L='/Users/ueli/Documents/semio/';seen=set();miss={}
def go(m,by):
    todo=[(m,by)]
    while todo:
        m,by=todo.pop()
        if m in seen: continue
        seen.add(m)
        if not os.path.exists(m): miss[m]=by;continue
        t=re.sub(r'(?m)^\s*#.*$','',open(m,encoding='utf8').read());d=os.path.dirname(m)
        c=[p for p in re.findall(r'\bpath\s*=\s*"([^"]+)"',t) if not p.endswith('.rs')]
        w=re.search(r'(?ms)^members\s*=\s*\[(.*?)^\]',t)
        if w: c+=[p for p in re.findall(r'"([^"]+)"',w.group(1)) if '*' not in p]
        todo+=[(os.path.normpath(os.path.join(d,p,'Cargo.toml')),m) for p in c]
for r in ('🧰️framework/Cargo.toml','Cargo.toml'):
    if os.path.exists(L+r): go(L+r,'root')
print(len(seen),'manifests followed,',len(miss),'missing',file=sys.stderr)
for m,b in sorted(miss.items()): print(m.replace(L,'')+'\t'+b.replace(L,''))
sys.exit(1 if miss else 0)

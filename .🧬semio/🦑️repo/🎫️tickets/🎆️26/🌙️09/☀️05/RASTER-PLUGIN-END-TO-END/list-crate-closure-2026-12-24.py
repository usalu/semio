import sys,os,re
def walk(path,seen,test):
    if path in seen or not os.path.exists(path): return
    text=open(path,encoding='utf-8').read(); seen[path]=(len(text.encode()),text.count('\n'),test)
    base=os.path.dirname(path)
    stem=os.path.basename(path)
    pending=[];cfg=False
    for line in text.split('\n'):
        s=line.strip()
        if s.startswith('//'): continue
        if 'cfg(test)' in s: cfg=True
        m=re.search(r'#\[path\s*=\s*"([^"]+)"\]',s)
        if m: pending.append(m.group(1))
        m=re.search(r'\bmod\s+(\w+)\s*;',s)
        if m:
            target=os.path.normpath(os.path.join(base,pending[-1])) if pending else os.path.join(base,m.group(1),'🦀️.rs')
            walk(target,seen,test or cfg)
            pending=[];cfg=False
        elif s and not s.startswith('#'): cfg=False;pending=[]
for root in sys.argv[1:]:
    seen={}; walk(root,seen,False)
    print('##',root)
    for p,(b,l,t) in seen.items(): print(f'{b:7} {l:5} {"T" if t else " "} {p}')
    print('lib',sum(b for b,l,t in seen.values() if not t),sum(l for b,l,t in seen.values() if not t),'test',sum(b for b,l,t in seen.values() if t))

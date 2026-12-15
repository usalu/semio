import os,re,sys
root=os.path.abspath(sys.argv[1]);start=[os.path.abspath(p) for p in sys.argv[2:]]
imp=re.compile(r'(?:\bfrom|\bimport)\s*["\'](\.{1,2}/[^"\']+)["\']|import\(\s*["\'](\.{1,2}/[^"\']+)["\']\s*\)')
pp=re.compile(r'constructor\s*\(([^)]*)\)')
mod=re.compile(r'(?:^|,)\s*(public|private|protected|readonly)\s+\w+\s*[:?,=]')
seen=set();stack=list(start)
while stack:
    f=stack.pop()
    if f in seen or not os.path.isfile(f):continue
    seen.add(f);s=open(f,encoding='utf8',errors='ignore').read()
    if f.endswith(('.ts','.mts')):
        for m in pp.finditer(s):
            if mod.search(m.group(1)):print(os.path.relpath(f,root),':',s[:m.start()].count('\n')+1)
        if re.search(r'^\s*(export\s+)?(const\s+)?enum\s',s,re.M) or re.search(r'^\s*(export\s+)?namespace\s',s,re.M):print(os.path.relpath(f,root),': enum/namespace')
    for m in imp.finditer(s):
        p=m.group(1) or m.group(2);stack.append(os.path.normpath(os.path.join(os.path.dirname(f),p)))
print('scanned',len(seen),file=sys.stderr)

import os,re
exec(open('/private/tmp/claude-501/s/570836594161/scratchpad/engine-split/deps.py').read().split("for name,root in")[0])
def code(p): return '\n'.join(re.sub(r'//.*$','',l) if '"' not in l else ('' if l.lstrip().startswith('//') else l) for l in open(p,encoding='utf8').read().split('\n'))
LF=[f for f,_ in mods(E+'/🗃️session/🦀️.rs',0)]; UF=[f for f,_ in mods(E+'/🦀️.rs',0)]
def rel(f): return f[len(E)+1:]
defs={}
for f in LF:
    for m in re.finditer(r'^\s*(pub(?:\([a-z]+\))? )?(?:const |async )?(fn|struct|enum|const|static|type) (\w+)',code(f),re.M):
        defs.setdefault(m[3],[]).append((m[1],rel(f),m[2]))
updefs=set()
for f in UF:
    updefs|=set(re.findall(r'\b(?:fn|struct|enum|const|static|type) (\w+)',code(f)))
print('--- upper uses non-pub lower item')
for n,v in defs.items():
    if all(x[0]=='pub ' for x in v) or n in updefs: continue
    for f in UF:
        for i,l in enumerate(code(f).split('\n'),1):
            if re.search(r'(\.|::)%s\b\s*[\(:]|(?<![\.\w])%s\('%(n,n),l): print(n,v,rel(f),i,l.strip()[:120])
print('--- lower uses upper-only names')
lowdefs=set(defs)
for f in LF:
    for i,l in enumerate(code(f).split('\n'),1):
        for m in re.finditer(r'(?:\bself|\bbrep|\bkernel|\bk|Self|BrepSession|staging)(?:\.|::)(\w+)',l):
            if m[1] in updefs and m[1] not in lowdefs: print(rel(f),i,m[0])
        if re.search(r'\bBrep\b',l): print('Brep',rel(f),i,l.strip()[:100])
print('--- lower pub fields/private fields read from upper')
fields={}
for f in LF:
    for m in re.finditer(r'^(pub )?struct (\w+)[^{;]*\{(.*?)^\}',code(f),re.M|re.S):
        for fm in re.finditer(r'^\s*(pub(?:\([a-z]+\))? )?(\w+):',m[3],re.M):
            if fm[1]!='pub ': fields.setdefault(fm[2],[]).append((m[2],fm[1]))
for n,v in fields.items():
    for f in UF:
        for i,l in enumerate(code(f).split('\n'),1):
            if re.search(r'\.%s\b(?!\()'%n,l): print(n,v,rel(f),i,l.strip()[:100])

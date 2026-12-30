import re,glob
files=[f for f in ['🦀️.rs']+sorted(glob.glob('*/🦀️.rs')+glob.glob('⏱️jobs/*/🦀️.rs')) if not f.startswith(('🧪','📦','🧱','🧭'))]
src={f:open(f).read() for f in files}
def strip(s): return re.sub(r'//[^\n]*','',s)
defs={}
for f,s in src.items():
    for m in re.finditer(r'^(?:pub(?:\([a-z]+\))? )?(?:async )?(?:fn|struct|enum|const|trait|type|static) (\w+)',s,re.M):
        defs.setdefault(m[1],f)
for f,s in src.items():
    t=strip(s); use={}
    for n,d in defs.items():
        if d!=f and re.search(r'(?<![\w.])%s\b'%n,t): use.setdefault(d,[]).append(n)
    print('==',f); 
    for d,l in use.items(): print('    ',d,':',' '.join(l))

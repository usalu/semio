"""Names and signatures the EN 1998 patches remove or change, against their uses in a rehearsed end state."""
import re,sys,pathlib
T,E=map(pathlib.Path,sys.argv[1:3]); P=E/'✏️s/🔌️plugins/📕️norm'
files={}
for f in P.rglob('*.rs'):
    s=str(f)
    if 'en1998' in s or '🗿️artifacts' not in s: files[f]=f.read_text(encoding='utf8')
D=re.compile(r'^\s*pub(?:\([^)]*\))? (?:const |async |unsafe )*(fn|const|static|struct|enum|mod|type|trait|macro) (\w+)(.*)$')
def short(f): return str(f).split('✳️any/')[-1].split('📕️norm/')[-1]
seen=set()
for p in ['en1998-q-factor','en1998-schema-fields','en1998-modal','en1998-rules','stated-zeros-en1998']:
    t=(T/f'{p}.patch').read_text(encoding='utf8',errors='replace')
    rem,add={}, {}
    for l in t.split('\n'):
        if l[:3] in('---','+++'): continue
        if l[:1] in '-+' and l:
            m=D.match(l[1:])
            if m: (rem if l[0]=='-' else add).setdefault((m[1],m[2]),[]).append(m[3])
            f=re.match(r'\s*pub (\w+): ([^,]+),',l[1:])
            if f: (rem if l[0]=='-' else add).setdefault(('field',f[1]),[]).append(f[2])
    for k,v in rem.items():
        if k in add and sorted(add[k])==sorted(v): continue
        kind=('changed' if k in add else 'REMOVED')
        uses=[(short(f),i+1,l.strip()[:150]) for f,s in files.items() for i,l in enumerate(s.split('\n')) if re.search(r'(?<![\w])'+k[1]+r'\b',l)] if kind=='REMOVED' or k[0]=='fn' else []
        print(f'== {p}: {kind} {k[0]} {k[1]}'); print('   old',v[0][:170]); 
        if k in add: print('   new',add[k][0][:170])
        for u in uses[:14]: print('     ',*u)

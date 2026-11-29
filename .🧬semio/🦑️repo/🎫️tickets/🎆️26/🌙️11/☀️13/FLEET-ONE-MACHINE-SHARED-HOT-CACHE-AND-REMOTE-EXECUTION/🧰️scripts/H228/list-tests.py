"""Lists the test files of the checkout the way the law test discovers them: JS/TS files importing a runner, Rust files under a tests directory, Go _test files. Prints path<TAB>imports(bun|vitest|both|none)."""
import os,re,sys,json
R=sys.argv[1]; pol=json.load(open(sys.argv[2]))
skip=set(pol['discovery']['skip'])
imp={r['id']:re.compile('|'.join(r['imports'])) for r in pol['runners'] if r['imports']}
out=[]
for top in pol['discovery']['roots']:
    base=os.path.join(R,top)
    if not os.path.isdir(base): continue
    for d,ds,fs in os.walk(base):
        ds[:]=[x for x in ds if x not in skip and not os.path.islink(os.path.join(d,x))]
        for f in fs:
            p=os.path.relpath(os.path.join(d,f),R)
            parts=p.split('/')
            if f.endswith('_test.go'): out.append((p,'none'));continue
            if f.endswith('.rs'):
                if any(x in ('🧪️tests','tests') for x in parts[:-1]): out.append((p,'none'))
                continue
            if re.search(r'\.(ts|tsx|mts|js|mjs)$',f):
                if os.path.islink(os.path.join(d,f)): continue
                t=open(os.path.join(d,f),encoding='utf8',errors='ignore').read()
                found=[k for k,v in imp.items() if v.search(t)]
                if found: out.append((p,'both' if len(found)>1 else found[0]))
for p,i in sorted(out): print(p+'\t'+i)

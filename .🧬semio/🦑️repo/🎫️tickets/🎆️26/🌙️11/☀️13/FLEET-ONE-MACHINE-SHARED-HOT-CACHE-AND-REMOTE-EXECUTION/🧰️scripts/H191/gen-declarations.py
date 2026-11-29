import os,re,json,sys,collections,subprocess
sys.path.insert(0,os.path.dirname(__file__))
R='/Users/ueli/Documents/semio'
SKIP={'node_modules','target','dist','.cache','🗑️generated','bazel-out','.nx','.git','generated'}
TOP_SKIP={'.🧬semio','staged','temp','tmp','test-results','holder','fl','native','--print','-vV','undefined','bazel-out','node_modules','dist','🧬semio-tmp-unused'}
BUN=[r'\{[^}]*\b(test|it|describe)\b[^}]*\}\s*from\s*["\']bun:test["\']',r'\{[^}]*\b(test|it|describe)\b[^}]*\}\s*from\s*["\'][^"\']*/🧪️test/🟦️\.ts["\']']
VIT=[r'\{[^}]*\b(test|it|describe)\b[^}]*\}\s*from\s*["\']vitest["\']']
BUNRE=re.compile('|'.join(BUN));VITRE=re.compile('|'.join(VIT))
TSX=('.ts','.tsx','.mts','.js','.mjs')
STRONG_DOM=re.compile(r'@vitest-environment\s+(jsdom|happy-dom)|from\s*["\'](@testing-library/[a-z-]+|jsdom|happy-dom|react-dom(/[a-z-]+)?)["\']')
BROWSER=re.compile(r'@vitest-environment\s+browser|from\s*["\'](@vitest/browser[a-z/-]*|playwright)["\']')
WEAK_DOM=re.compile(r'\bdocument\.|\bwindow\.|HTMLElement|\bnavigator\.')
TABLE_ROOTS=json.load(open(sys.argv[2]))['tables'] if len(sys.argv)>2 else []
def owners(table,module):
    if module in table["helpers"]:return None
    suites=table["suites"]
    chosen=[x for x in suites if "testNamePattern" not in x and module in x.get("files",[])]
    if not chosen:
        depth=-1
        for x in suites:
            for tree in x.get("trees",[]):
                prefix=tree.rstrip("/")+"/"
                if not module.startswith(prefix):continue
                if len(prefix)>depth:depth,chosen=len(prefix),[x]
                elif len(prefix)==depth and x not in chosen:chosen.append(x)
    return [x["id"] for x in chosen+[x for x in suites if "testNamePattern" in x and module in x.get("files",[])]]
_tables={}
def table_owned(p):
    for t in TABLE_ROOTS:
        r=t['root']+'/'
        if p.startswith(r):
            rel=p[len(r):].split('/')
            if p.endswith('.ts') and '🧪️tests' in rel[:-1] and 'node_modules' not in rel and BUNRE.search(open(os.path.join(R,p),errors='ignore').read()):
                table=_tables.setdefault(t['table'],json.load(open(os.path.join(R,t['table']))))
                found=owners(table,p[len(r):])
                return found is None or bool(found)
    return False
OVERRIDES=json.load(open(os.environ['OVERRIDES'])) if os.environ.get('OVERRIDES') else {}
def classify(p):
    k=classify_raw(p)
    if k and k[0]=='vitest' and p in OVERRIDES:return ('vitest',OVERRIDES[p],'')
    return k
def classify_raw(p):
    parts=p.split('/')
    if p.endswith(TSX):
        t=open(os.path.join(R,p),errors='ignore').read()
        b=bool(BUNRE.search(t));v=bool(VITRE.search(t))
        if b and v:return ('both','node','')
        if b:
            flag='dom' if (STRONG_DOM.search(t) or WEAK_DOM.search(t)) else ''
            return ('bun-test','node',flag)
        if v:
            if BROWSER.search(t):return ('vitest','browser','')
            if STRONG_DOM.search(t):return ('vitest','dom','')
            if WEAK_DOM.search(t):return ('vitest','dom','weak')
            return ('vitest','node','')
        return None
    if p.endswith('_test.go'):return ('go-test','native','')
    if p.endswith('.rs') and ('🧪️tests' in parts[:-1] or 'tests' in parts[:-1]):return ('cargo-test','native','')
    return None
def universe():
    out=[]
    for flags in ([],['-o','--exclude-standard']):
        out+=subprocess.run(['git','-C',R,'ls-files','-z']+flags,capture_output=True).stdout.decode().split('\0')
    return sorted(p for p in set(out) if p and not p.startswith('.🧬semio/') and not any(c in SKIP for c in p.split('/')[:-1]) and p.split('/')[0] not in TOP_SKIP and os.path.isfile(os.path.join(R,p)))
def main():
    rows=[];ambiguous=[]
    for p in universe():
        k=classify(p)
        if not k:continue
        if k[0]=='both':ambiguous.append((p,'imports both runners'));continue
        if k[0]=='bun-test' and table_owned(p):continue
        if k[2]=='dom':ambiguous.append((p,'bun test mentions a DOM global'))
        if k[2]=='weak':ambiguous.append((p,'vitest weak DOM signal, declared dom'))
        rows.append((p,k[0],k[1]))
    return rows,ambiguous
CLASS={'bun-test':'ts','vitest':'ts','cargo-test':'rs','go-test':'go'}
def paths_for(rows):
    byclass=collections.defaultdict(list)
    for p,r,e in rows:byclass[CLASS[r]].append((p,(r,e)))
    out=collections.defaultdict(list)
    for cls,items in byclass.items():
        trie={}
        for p,key in items:
            node=trie
            parts=p.split('/')
            for d in parts[:-1]:node=node.setdefault(d,{})
            node.setdefault('\0files',[]).append((parts[-1],key))
        def keys(node):
            s=set()
            for k,v in node.items():
                if k=='\0files':s|={x[1] for x in v}
                else:s|=keys(v)
            return s
        def emit(node,prefix):
            ks=keys(node)
            if len(ks)==1 and prefix:
                out[next(iter(ks))].append('/'.join(prefix))
                return
            for k,v in sorted(node.items()):
                if k=='\0files':
                    for name,key in v:out[key].append('/'.join(prefix+[name]))
                else:emit(v,prefix+[k])
        emit(trie,[])
    return out
if __name__=='__main__':
    rows,amb=main()
    out=paths_for(rows)
    res={'rows':[{'runner':k[0],'environment':k[1],'paths':sorted(v)} for k,v in sorted(out.items())],'ambiguous':amb,'count':len(rows)}
    json.dump(res,open(sys.argv[1],'w'),ensure_ascii=False,indent=1)
    print(len(rows),'files;',sum(len(r['paths']) for r in res['rows']),'paths;',len(amb),'ambiguous')
    for r in res['rows']:print(r['runner'],r['environment'],len(r['paths']))

"""🛂️ Warns of checks with a closed list of four or more fields that lack one or two fields which a closed JSON schema, or a TypeScript type of the same file, names beside the same others: such a check refuses a right message silently. A place counts only if the field stands nowhere within twelve lines of the check. With a stage, its texts lie over live and only places whose check or schema it brings are told. Not seen: checks in Rust, lists under four names, checks without a list, fields the schema lacks too, file identities, the repo's own schema catalogue. Warns only, exit 0. Reads only. Usage, from the checkout root: python3 -I checks-that-lack-a-field.py [<stage without -stage>] [--all]"""
import json,os,re,subprocess,sys
a=[x for x in sys.argv[1:] if x!='--all'];T=os.path.expanduser('~/.local/share/semio/')+a[0]+'-stage/' if a else '';tree=T+'tree/'
if T and not os.path.isdir(tree):sys.exit('no such stage')
own={os.path.relpath(os.path.join(r,f),tree) for r,_,g in os.walk(tree) for f in g} if T else set()
if T and not any(f.endswith(('.ts','.tsx','.json')) for f in own):print('brings no TypeScript and no schema');sys.exit()
F=sorted({f for f in subprocess.run(['git','-c','core.quotepath=off','ls-files','--cached','--others','--exclude-standard','--','🧰️framework','✏️s','🌎️hub'],capture_output=True,text=True).stdout.split('\n') if f}|own)
def text(f):
    try:return open(tree+f if f in own else f,encoding='utf8',errors='replace').read()
    except OSError:return ''
S=[];C=[];K=[]
def walk(v,f,n):
    if isinstance(v,dict):
        p=v.get('properties')
        if isinstance(p,dict) and len(p)>=4 and False in (v.get('additionalProperties'),v.get('unevaluatedProperties')):S.append((frozenset(p),f,n))
        for k,x in v.items():walk(x,f,k if k not in('properties','items','oneOf','anyOf','allOf','then') else n)
    elif isinstance(v,list):
        for x in v:walk(x,f,n)
L=re.compile(r'\[\s*("[\w", \t\r\n]{10,1800}?)\](?:\s*,\s*\[([\w", \t\r\n]{0,1800})\])?');Y=re.compile(r'(?:type|interface)\s+(\w+)[^{;]{0,160}\{([^{}]{20,3000})\}');V={}
for f in F:
    if f.endswith('.json') and not f.endswith('package.json'):
        t=text(f)
        if len(t)<2<<20 and ('additionalProperties' in t or 'unevaluatedProperties' in t):
            try:walk(json.loads(t),f,'')
            except ValueError:pass
    elif f.endswith(('.ts','.tsx')) and '🧪️' not in f and '.test.' not in f and 'schema-scope-catalog' not in f:
        t=text(f)
        if not re.search(r'exact|[oO]bject\(|[kK]eys\(|closed',t):continue
        for m in L.finditer(t):
            k=frozenset(re.findall(r'"(\w+)"',m[1]+(m[2] or '')))
            if len(k)>=4:C.append((k,f,t.count('\n',0,m.start())+1));V[f]=t.split('\n')
        for m in Y.finditer(t):
            k=frozenset(re.findall(r'(?:^|[;,\n{])\s*(?:readonly\s+)?(\w+)\??\s*:',m[2]))
            if len(k)>=4:K.append((k,f,m[1]))
by={}
for x in K:by.setdefault(x[1],[]).append(x)
same={p for p,_,_ in S};aside=shown=0;I={'mode','nlink','ctimeNs','dev','ino','mtimeNs'}
for k,f,n in C:
    if k in same:continue
    B=[(len(k-p),len(p-k),sorted(p-k),g,name) for p,g,name in S+by.get(f,[]) if 0<len(p-k)<=2 and len(p&k)>=max(4,.8*len(k)) and len(k-p)<=max(1,len(k)//3) and not (p-k)&I and (not T or f in own or g in own)]
    if not B:continue
    _,_,lack,g,name=min(B,key=str);near='\n'.join(V[f][max(0,n-13):n+13]);miss=[x for x in lack if x!='$schema' and not re.search(r'\b'+re.escape(x)+r'\b',near)]
    if not miss and '--all' not in sys.argv:aside+=1;continue
    shown+=1;print(f'LOOK AT {f}:{n}\n   does not list {", ".join(miss or lack)}, which {name or "the schema"} in {g} names beside the same others')
print(f'{len(C)} checks against {len(S)} closed schemas: {shown} to look at, {aside} set aside because the field stands near the check')

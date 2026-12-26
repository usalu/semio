import os,re,collections,json
L='/private/tmp/l2n'; V='/Users/ueli/Documents/semio'
SKIP={'.cache','node_modules','.git','.nx','target','dist','🗑️generated','.venv','w','.🧬semio'}
def tops(text):
    depth=0; out=collections.Counter()
    text=re.sub(r'"(\\.|[^"\\\n])*"',lambda m:'"s:'+str(hash(m.group(0))%10**8)+'"',text)
    attrs=[]
    for line in text.split('\n'):
        s=line.strip()
        if s.startswith('//'): continue
        if s.startswith('#['): attrs.append(s); 
        code=re.sub(r'^(#\[[^\]]*\]\s*)+','',s)
        if depth==0:
            cfg=' '.join(a for a in attrs if 'cfg' in a)
            m=re.match(r'(?:pub(?:\([a-z]+\))?\s+)?mod\s+(\w+)\s*[;{]',code)
            if m: out['mod '+m.group(1)+' '+cfg]+=1
            elif re.match(r'(?:pub(?:\([a-z]+\))?\s+)?use\s.*;$',code): out['use '+code+' '+cfg]+=1
            elif (m:=re.match(r'(?:pub(?:\([a-z]+\))?\s+)?(?:const\s+fn|async\s+fn|unsafe\s+fn|fn|struct|enum|trait|const|static|type)\s+(\w+)',code)) and m.group(1)!='_': out['item '+m.group(1)+' '+cfg]+=1
        if code and not s.startswith('#['): attrs=[]
        depth+=code.count('{')-code.count('}')
    return out
n=0
for d,ds,fs in os.walk(L):
    ds[:]=[x for x in ds if x not in SKIP and not os.path.islink(os.path.join(d,x))]
    for f in fs:
        if not f.endswith('.rs'): continue
        p=os.path.join(d,f); r=os.path.relpath(p,L)
        try: a=open(p,encoding='utf-8').read()
        except Exception: continue
        lv=os.path.join(V,r); b=open(lv,encoding='utf-8').read() if os.path.exists(lv) else ''
        if a==b: continue
        n+=1
        ca=tops(a); cb=tops(b)
        bad=[k for k,v in ca.items() if v>1 and v>cb.get(k,0)]
        if bad: print(r[-110:],[k[:70] for k in bad[:4]])
print('scanned',n)

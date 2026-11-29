import re,sys,collections
pat=re.compile(r'^graph: (.+?) has run (\d+) s with (\d+) rows and is parked: (.*?)(?: \[| / |$)')
def reason(t):
    for k in ['inferring in this process','resolving closure references in the parent','waiting for a farm child to verify','waiting for a farm child to look','waiting for a farm child to infer','waiting for a farm child to resolve']:
        if t.startswith(k):return k
    return t[:60]
for path in sys.argv[1:]:
    mx={};rs=collections.Counter();lines=0
    for l in open(path,encoding='utf8',errors='replace'):
        m=pat.match(l)
        if not m:continue
        n,s,_,t=m.groups();s=int(s);r=reason(t);lines+=1
        key=(n,r)
        mx[key]=max(mx.get(key,0),s)
    print('==',path,lines,'park lines;',len({k[0] for k in mx}),'projects')
    byr=collections.defaultdict(int)
    for (n,r),s in mx.items():byr[r]+=s
    for r,s in sorted(byr.items(),key=lambda x:-x[1]):print(f'  {s:7d} s summed max-run  {r}')
    for (n,r),s in sorted(mx.items(),key=lambda x:-x[1])[:12]:print(f'   {s:5d} s {n}  [{r}]')

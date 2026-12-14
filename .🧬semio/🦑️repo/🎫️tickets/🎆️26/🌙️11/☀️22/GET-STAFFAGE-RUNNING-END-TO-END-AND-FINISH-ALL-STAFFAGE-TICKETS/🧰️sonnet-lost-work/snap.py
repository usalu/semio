import json,urllib.parse,sys,hashlib,os,subprocess
R='/Users/ueli/Documents/semio'
S='🎓️teaching/🏛️architecture/🧍️staffage/'
TK='.🧬semio/🦑️repo/🎫️tickets/'
def rel(p):
    if p.startswith(S): return True
    if p.startswith(TK):
        a=p.split('/')
        return len(a)>6 and 'STAFFAGE' in a[6]
    return False
out={}
for name in ['1797129052678-000000-g1-m12','1797146201066-000000-g1-server']:
    d=json.load(open(f'/Volumes/semio-store/v1/snapshots/g1-server/{name}.json'))['manifest']
    m={}
    for k,v in d.items():
        p=urllib.parse.unquote(k)
        if rel(p): m[p]=v
    out[name]=m
json.dump(out,open(sys.argv[1],'w'),ensure_ascii=False)
print({k:len(v) for k,v in out.items()})

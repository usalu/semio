import json,re,sys,collections,os,subprocess
R='/Users/ueli/Documents/semio'
root=R+'/.cache/b/r/m/components/build-telemetry/'
pat=re.compile(r'^semio[-_](s[-_]artifact[-_]norm|s[-_]plugin[-_]norm|hub[-_]norm)')
def crates():
    out=subprocess.run(['find',R,'-name','Cargo.toml','-not','-path','*/node_modules/*','-not','-path','*/.cache/*','-not','-path','*/target/*','-not','-path','*/.git/*'],capture_output=True,text=True).stdout.split('\n')
    m={}
    for p in out:
        if not p:continue
        try:t=open(p,encoding='utf8').read()
        except:continue
        mm=re.search(r'^\[package\][^\[]*?^name\s*=\s*"([^"]+)"',t,re.M|re.S)
        if mm and pat.match(mm.group(1).replace('-','_')):m[mm.group(1).replace('-','_')]=os.path.dirname(p)
    return m
def srcmtime(d):
    best=0
    for dp,dn,fn in os.walk(os.path.dirname(os.path.dirname(d)) if d.endswith('rust') else d):
        for f in fn:
            if f.endswith(('.rs','.toml')):
                try:best=max(best,os.path.getmtime(os.path.join(dp,f)))
                except:pass
        break
    return best
def main():
    cr=crates()
    rows=collections.defaultdict(list)
    for name in ('units.jsonl','units-darwin-arm64.jsonl'):
        for l in open(root+name,encoding='utf8',errors='replace'):
            try:d=json.loads(l)
            except:continue
            k=d['key'];ident=k.split('|')[0]
            if '@' not in ident:continue
            c=ident.split('@')[1]
            if c in cr:rows[k].append((d['atMs'],d['peakRssBytes']/1048576,d.get('lines')))
    best={}
    for k,v in rows.items():
        c=k.split('@')[1].split('|');crate=c[0];target=c[1];prof=c[2];ty=c[3]
        r=max(v)
        g=(crate,target,ty,prof)
        best[g]=max(best.get(g,(0,0,0,'')),(r[0],r[1],r[2],k))
    res={}
    for (crate,target,ty,prof),(at,pk,lines,k) in best.items():
        g=(crate,target,ty)
        res.setdefault(g,[]).append((at,pk,prof))
    out=[]
    for (crate,target,ty),v in res.items():
        at,pk,prof=max(v)
        out.append((pk,crate,target,ty,prof,at,cr[crate]))
    out.sort(reverse=True)
    json.dump(out,open(sys.argv[1] if len(sys.argv)>1 else '/dev/stdout','w'))
main()

import re,os,sys,json,glob
R='/Users/ueli/Documents/semio'
NORM=R+'/✏️s/🔌️plugins/📕️norm'
LOCKS=lambda fam:[f'{NORM}/🗿️artifacts/{fam}/Cargo.lock',R+'/🌎️hub/Cargo.lock',R+'/✏️s/🧑‍💻dev/🧹️fixture-sweep/Cargo.lock',NORM+'/🏭️bridge/Cargo.lock']
def read(p):return open(p,encoding='utf8').read()
def write(p,t):open(p,'w',encoding='utf8').write(t)
def parse_manifest(path):
    t=read(path)
    name=re.search(r'^name = "([^"]+)"',t,re.M).group(1)
    sec=re.search(r'^\[dependencies\]\n(.*?)(?=^\[|\Z)',t,re.M|re.S).group(1)
    deps=[m.group(1) for m in re.finditer(r'^([a-z0-9-]+) = ',sec,re.M)]
    return name,deps
exec(open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'norm-lock-edit.py'),encoding='utf8').read())
def plumb_rows(fam,ver,parent,new,diffroot):
    """new=[(crate,folder)] under diffroot/🧱️rows/<folder>/📦️packages/🦀️rust"""
    famdir=f'{NORM}/🗿️artifacts/{fam}'
    # parent manifest
    pm=f'{diffroot}/📦️packages/🦀️rust/Cargo.toml'
    t=read(pm)
    if new[0][0] not in t:
        depl=''.join(f'{c} = {{ workspace = true }}\n' for c,_ in new)
        t=t.replace('[dependencies]\n','[dependencies]\n'+depl,1)
        feat=''.join(f', "{c}/test-support"' for c,_ in new)
        t=re.sub(r'(test-support = \["dep:serde")',lambda m:m.group(1)+feat,t,1)
        dev=''.join(f'{c} = {{ workspace = true, features = ["test-support"] }}\n' for c,_ in new)
        t=t.replace('[dev-dependencies]\n','[dev-dependencies]\n'+dev,1)
        write(pm,t)
    # family Cargo.toml
    ct=read(famdir+'/Cargo.toml')
    rel=lambda f:diffroot[len(famdir)+1:]+f'/🧱️rows/{f}/📦️packages/🦀️rust'
    if new[0][0] not in ct:
        parentline=re.search(r'^( *)"%s",\n'%re.escape(diffroot[len(famdir)+1:]+'/🟦️typescript-twin/📦️packages/🦀️rust'),ct,re.M)
        if not parentline:raise SystemExit('member anchor')
        ins=''.join(f'    "{rel(f)}",\n' for _,f in new)
        ct=ct[:parentline.end()]+ins+ct[parentline.end():]
        m=re.search(r'\[workspace\.dependencies\.%s\]\npath = "[^"]*"\n\n'%re.escape(parent),ct)
        deps=''.join(f'[workspace.dependencies.{c}]\npath = "{rel(f)}"\n\n' for c,f in new)
        ct=ct[:m.end()]+deps+ct[m.end():]
        write(famdir+'/Cargo.toml',ct)
    # script.ts
    sp=famdir+'/📦️packages/🦀️rust/📜️script.ts'
    if os.path.exists(sp):
        s=read(sp)
        if new[0][0] not in s:
            s=s.replace(f'"{parent}",',f'"{parent}",'+''.join(f'"{c}",' for c,_ in new))
            write(sp,s)
    # build-owners
    bp=R+'/📋️build-owners.json'
    b=read(bp)
    if new[0][0] not in b:
        m=re.search(r'    \{\n      "name": "%s",\n.*?\n    \},\n'%re.escape(parent),b,re.S)
        ent=''.join('    {\n      "name": "%s",\n      "root": "%s",\n      "manifest": "%s/Cargo.toml",\n      "packages": []\n    },\n'%(c,diffroot[len(R)+1:]+f'/🧱️rows/{f}/📦️packages/🦀️rust',diffroot[len(R)+1:]+f'/🧱️rows/{f}/📦️packages/🦀️rust') for c,f in new)
        b=b[:m.end()]+ent+b[m.end():]
        write(bp,b)
    # locks
    rowdeps={}
    for c,f in new:
        n,d=parse_manifest(f'{diffroot}/🧱️rows/{f}/📦️packages/🦀️rust/Cargo.toml');rowdeps[c]=[x for x in d]
    pn,pdeps=parse_manifest(pm)
    for lp in LOCKS(fam):
        _h,_b=lock_pkgs(read(lp));_p=[b for b in _b if pkg_name(b)==parent];noserde=bool(_p) and '"serde"' not in _p[0]
        edit_lock(lp,{c:[d for d in ds if not(noserde and d=='serde')] for c,ds in rowdeps.items()},{parent:([c for c,_ in new],[])})
if __name__=='__main__':
    pass

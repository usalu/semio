import os,hashlib,subprocess,glob,sys
R='/Users/ueli/Documents/semio/'
V='/Volumes/semio-store/v1/'
CODE=sorted(glob.glob(V+'bootstrap/code/*/files'))
IMPL=R+'.🧬semio/🦑️repo/⚡️cache/implementation/'
SEALED=sorted(glob.glob(R+'.cache/b/r/m/u/sealed/*'))
def sha(b):return hashlib.sha256(b).hexdigest()
def candidates(p):
    out={}
    def add(s,src,data):
        h=sha(data)
        out.setdefault(h,[]).append((src,s))
    for d in CODE:
        f=d+'/'+p
        if os.path.isfile(f):
            try:add(f,'code:'+d.split('/')[-2][:8],open(f,'rb').read())
            except Exception:pass
    for d in SEALED:
        if p.startswith('🧰️framework/'):
            f=d+'/'+p[len('🧰️framework/'):]
            if os.path.isfile(f):
                try:add(f,'sealed:'+d.split('/')[-1][:8],open(f,'rb').read())
                except Exception:pass
    for d in glob.glob(IMPL+'*'):
        for f in (d+'/'+p,d+'/files/'+p):
            if os.path.isfile(f):
                try:add(f,'impl:'+d.split('/')[-1][:8],open(f,'rb').read())
                except Exception:pass
    try:
        r=subprocess.run(['git','-C',R,'cat-file','blob','HEAD:'+p],capture_output=True)
        if r.returncode==0:add('HEAD:'+p,'git-HEAD',r.stdout)
    except Exception:pass
    return out

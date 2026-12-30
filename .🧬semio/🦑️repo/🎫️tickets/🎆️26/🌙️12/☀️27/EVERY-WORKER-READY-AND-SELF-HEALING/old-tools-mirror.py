"""🪞️ A scratch mirror by links with the files of old-tools-finding-stage copied over, the folders whose modules import them copied so their imports stay in the mirror: `<folder> [tests-only]`."""
import os,shutil,sys
L='/Users/ueli/Documents/semio';W=sys.argv[1];only=len(sys.argv)>2;S=os.path.expanduser('~/.local/share/semio/old-tools-finding-stage/tree')
B='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/'
REAL=[B+'🚢️fleet-status',B+'🌐️remote-execution/🚀️offload/🔬️checkout-test',B+'🌐️remote-execution/🛰️sidecar/🚦️ready']
def real(rel):
    cur=''
    for part in rel.split('/'):
        cur=os.path.join(cur,part);x=os.path.join(W,cur)
        if os.path.islink(x):
            to=os.readlink(x);os.unlink(x);os.mkdir(x)
            for n in os.listdir(to): os.symlink(os.path.join(to,n),os.path.join(x,n))
def put(rel,source):
    real(os.path.dirname(rel));t=os.path.join(W,rel);os.makedirs(os.path.dirname(t),exist_ok=True)
    if os.path.lexists(t): os.unlink(t)
    shutil.copy(source,t)
os.makedirs(W)
for n in os.listdir(L): os.symlink(os.path.join(L,n),os.path.join(W,n))
staged={os.path.relpath(os.path.join(d,f),S) for d,_,fs in os.walk(S) for f in fs}
for top in REAL:
    for d,ds,fs in os.walk(os.path.join(L,top)):
        ds[:]=[n for n in ds if n!='__pycache__']
        for f in fs: put(os.path.relpath(os.path.join(d,f),L),os.path.join(d,f))
for rel in staged:
    if not only or '🧪️' in rel: put(rel,os.path.join(S,rel))

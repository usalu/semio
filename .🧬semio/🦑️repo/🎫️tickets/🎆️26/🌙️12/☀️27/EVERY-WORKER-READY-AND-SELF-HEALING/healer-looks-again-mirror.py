"""🪞️ A scratch mirror by links with the files of a healer stage copied over, tests made real: `<folder> [tests-only]`."""
import os,shutil,sys
L='/Users/ueli/Documents/semio';W=sys.argv[1];only=len(sys.argv)>2;S=os.path.expanduser('~/.local/share/semio/healer-looks-again-stage/tree')
B='🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🚑️healer'
def real(rel):
    cur=''
    for part in rel.split('/'):
        cur=os.path.join(cur,part);x=os.path.join(W,cur)
        if os.path.islink(x):
            to=os.readlink(x);os.unlink(x);os.mkdir(x)
            for n in os.listdir(to): os.symlink(os.path.join(to,n),os.path.join(x,n))
def put(rel,source):
    real(os.path.dirname(rel));t=os.path.join(W,rel)
    if os.path.lexists(t): os.unlink(t)
    shutil.copy(source,t)
os.makedirs(W)
for n in os.listdir(L): os.symlink(os.path.join(L,n),os.path.join(W,n))
staged={os.path.relpath(os.path.join(d,f),S) for d,_,fs in os.walk(S) for f in fs}
for rel in staged:
    if not only or '🧪️' in rel or '🧬️' in rel: put(rel,os.path.join(S,rel))
for rel in [B+'/🧪️tests/🟦️.ts',B+'/🩹️held-release/🧪️tests/↩️restore.ts',B+'/🧪️tests/🧾️failure-text.test.ts']:
    if rel not in staged: put(rel,os.path.join(L,rel))

"""🪞️ A scratch mirror of the repository by links with the files of paused-heal-leaves-deliberate-stops-stage copied over: `<folder> [tests-only]` (tests-only: fixtures, tests and schema on live's programs)."""
import os,shutil,sys
L='/Users/ueli/Documents/semio';W=sys.argv[1];only=len(sys.argv)>2;S=os.path.expanduser('~/.local/share/semio/paused-heal-leaves-deliberate-stops-stage/tree')
def real(rel):
    cur=''
    for part in rel.split('/'):
        cur=os.path.join(cur,part);x=os.path.join(W,cur)
        if os.path.islink(x):
            to=os.readlink(x);os.unlink(x);os.mkdir(x)
            for n in os.listdir(to): os.symlink(os.path.join(to,n),os.path.join(x,n))
os.makedirs(W)
for n in os.listdir(L): os.symlink(os.path.join(L,n),os.path.join(W,n))
for d,_,files in os.walk(S):
    for f in files:
        rel=os.path.relpath(os.path.join(d,f),S)
        if only and '🧪️' not in rel and '🧬️' not in rel: continue
        real(os.path.dirname(rel));t=os.path.join(W,rel)
        if os.path.islink(t): os.unlink(t)
        shutil.copy(os.path.join(d,f),t)
H='🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🚑️healer/🧪️tests/🟦️.ts'
real(os.path.dirname(H));t=os.path.join(W,H)
if os.path.islink(t): os.unlink(t);shutil.copy(os.path.join(L,H),t)

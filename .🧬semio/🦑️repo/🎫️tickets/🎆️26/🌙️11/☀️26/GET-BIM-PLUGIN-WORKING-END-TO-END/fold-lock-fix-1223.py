"""🧷️ Folds converge-1223e-lock-fix.patch into the model lock section of converge-1223e-4-manifests.patch, on scratch copies."""
import os,re,shutil,subprocess,sys,tempfile
root=os.getcwd()
T=os.path.dirname(os.path.abspath(__file__))
chain=['entities-split-live-1223.patch']+[f'converge-1223e-{n}.patch' for n in ('0-prerequisites','1-schema','2-io','3-editor','4-manifests')]
lock='✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.lock'
work=tempfile.mkdtemp()
os.makedirs(os.path.join(work,os.path.dirname(lock)))
shutil.copy(lock,os.path.join(work,lock))
def sections(path):
    text=open(os.path.join(T,path),encoding='utf-8',newline='').read()
    start=r'(?m)^(?=diff )' if re.search(r'(?m)^diff ',text) else r'(?m)^(?=--- )'
    return [s for s in re.split(start,text) if s]
def is_lock(s):
    return '\n+++ b/'+lock in s
def apply(s):
    r=subprocess.run(['patch','-p1','-s','--no-backup-if-mismatch'],input=s,text=True,capture_output=True,cwd=work)
    if r.returncode: sys.exit('does not apply: '+r.stdout+r.stderr)
target=chain[-1]
for p in chain[:-1]:
    for s in sections(p):
        if is_lock(s): apply(s)
before=open(os.path.join(work,lock),encoding='utf-8').read()
own=[s for s in sections(target) if is_lock(s)]
assert len(own)==1,len(own)
apply(own[0])
for s in sections('converge-1223e-lock-fix.patch'):
    if is_lock(s): apply(s)
after=open(os.path.join(work,lock),encoding='utf-8').read()
import difflib
body=''.join(difflib.unified_diff(before.splitlines(True),after.splitlines(True),'a/'+lock,'b/'+lock))
head=own[0][:own[0].index('--- a/')]
text=open(os.path.join(T,target),encoding='utf-8',newline='').read()
assert text.count(own[0])==1
new=text.replace(own[0],head+body)
open(os.path.join(T,target),'w',encoding='utf-8',newline='').write(new)
ids=re.findall(r'\[\[package\]\]\nname = "([^"]+)"\nversion = "([^"]+)"',after)
dup=sorted({i for i in ids if ids.count(i)>1})
versions=set(ids); names={}
for n,v in ids: names.setdefault(n,set()).add(v)
dangling=[d for d in re.findall(r'(?m)^ "([^" ]+ [0-9][^" ]*)',after) if d.split()[1] not in names.get(d.split()[0],set())]
print('duplicates',dup,'dangling',dangling[:5],len(dangling))
shutil.rmtree(work)

"""Composes a throwaway test stage from the layers given after the target, lowest first, over the live tree; a file a layer recorded on other content than what lies below is merged three-way, else listed and skipped.
Usage: ready-true-cause-compose.py <target> <stage>..."""
import hashlib,json,os,shutil,sys
S=os.path.expanduser('~/.local/share/semio/')
os.chdir('/Users/ueli/Documents/semio')
target,chain=S+os.path.basename(sys.argv[1].rstrip('/')),sys.argv[2:]
if not os.path.abspath(target).startswith(os.path.abspath(S)+os.sep) or not os.path.basename(target).endswith('-stage'): raise SystemExit('the composition may only be written into the stage folder: '+target)
import subprocess,tempfile
def merged(base,ours,theirs):
  if None in (base,ours,theirs): return None
  with tempfile.TemporaryDirectory() as d:
    names=[os.path.join(d,n) for n in ('ours','base','theirs')]
    for n,data in zip(names,(ours,base,theirs)): open(n,'wb').write(data)
    run=subprocess.run(['git','merge-file','-p',*names],capture_output=True,stdin=subprocess.DEVNULL)
  return run.stdout if run.returncode==0 else None
def read(p): return open(p,'rb').read() if os.path.isfile(p) else None
h=lambda d: None if d is None else hashlib.sha256(d).hexdigest()
current,skipped={},[]
for name in chain:
  m=json.load(open(S+name+'/stage.json'))
  for at,_,names in os.walk(S+name+'/tree'):
    for n in names:
      if n=='.DS_Store': continue
      p=os.path.relpath(os.path.join(at,n),S+name+'/tree')
      data=read(os.path.join(at,n)); below=current[p] if p in current else read(p)
      if data==below: continue
      recorded=m['bases'].get(p)
      if h(below)==recorded: current[p]=data; continue
      kept=read(S+name+'/base/'+p)
      if h(kept)!=recorded: kept=read(S+name+'/base/'+str(recorded))
      both=merged(kept,below,data) if h(kept)==recorded else None
      if both is None: skipped.append((name,p))
      else: current[p]=both; print('three-way',name,p.split('🔨️modules/')[-1])
  for p in m.get('deletes',[]):
    below=current[p] if p in current else read(p)
    if h(below)==m['bases'].get(p): current[p]=None
    elif below is not None: skipped.append((name,p))
shutil.rmtree(target,ignore_errors=True); os.makedirs(target+'/tree')
bases,deletes={},[]
for p,data in current.items():
  live=read(p)
  if data==live: continue
  bases[p]=h(live)
  if data is None: deletes.append(p); continue
  os.makedirs(os.path.dirname(target+'/tree/'+p),exist_ok=True); open(target+'/tree/'+p,'wb').write(data)
json.dump({"version":1,"id":os.path.basename(target),"lane":"agent","title":"test composition","bases":bases,"deletes":sorted(deletes)},open(target+'/stage.json','w'),ensure_ascii=False)
print(chain,'files',len(bases),'skipped',len(skipped))
for name,p in skipped: print('  ',name,p.split('🔨️modules/')[-1])

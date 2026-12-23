# 🧷️ Reports a file edited on this machine that returned to the last commit's content; it writes nothing, because that content can be another machine's newer version. python3 keep-local-edits.py
# ↩️ A return that is right is named in accepted-reverts.txt.
import json,os,subprocess,time,hashlib
os.chdir('/Users/ueli/Documents/semio')
here=os.path.dirname(os.path.abspath(__file__)); store=here+'/🗑️generated/shared/local-edits'; os.makedirs(store,exist_ok=True)
extra=[l.strip() for l in open(here+'/kept-files.txt',encoding='utf8') if l.strip()]
def blob(data): return hashlib.sha1(b'blob %d\0'%len(data)+data).hexdigest()
def read(p):
    try: return open(p,'rb').read()
    except OSError: return None
def tree():
    out={}
    for e in subprocess.run(['git','ls-tree','-r','-z','f7277870b18d'],capture_output=True).stdout.decode().split('\0'):
        if e: a,p=e.split('\t',1); out[p]=a.split()[2]
    return out
def accepted():
    try: return {l.strip() for l in open(here+'/accepted-reverts.txt',encoding='utf8')}
    except OSError: return set()
head=None; known={}; seen=0; paths=set(extra)
while True:
    now=subprocess.run(['git','rev-parse','HEAD'],capture_output=True).stdout
    if now!=head: head=now; base=tree()
    size=os.path.getsize('.cache/f/unpublished-edits.jsonl')
    if size!=seen:
        seen=size
        for l in open('.cache/f/unpublished-edits.jsonl',encoding='utf8'):
            try: p=json.loads(l)['path']
            except (ValueError,KeyError): continue
            if '🎫️tickets' not in p: paths.add(p)
    for p in paths:
        try: s=os.stat(p)
        except OSError: continue
        old=known.get(p)
        if old and old[0]==(s.st_mtime_ns,s.st_size): continue
        data=read(p)
        if data is None: continue
        b=blob(data); keep=f'{store}/{hashlib.sha1(p.encode()).hexdigest()}'
        if b!=base.get(p): open(keep,'wb').write(data)
        elif os.path.exists(keep) and p in accepted():
            os.remove(keep); print(time.strftime('%H:%M:%S'),'revert accepted',p,flush=True)
        elif os.path.exists(keep): print(time.strftime('%H:%M:%S'),'returned to the last commit',p,'our text:',keep,flush=True)
        known[p]=((s.st_mtime_ns,s.st_size),)
    time.sleep(3)

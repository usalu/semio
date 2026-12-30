"""🔗️ Joins install-ready-marker-stage and dependencies-rebuild-after-change-stage for one test run and one landing; both start from live. Prints the merge results."""
import json,os,hashlib,shutil,subprocess,tempfile
R='/Users/ueli/Documents/semio/';S=os.path.expanduser('~/.local/share/semio/');A,B=S+'install-ready-marker-stage/',S+'dependencies-rebuild-after-change-stage/';O=S+'marker-and-rebuild-joined-stage/'
rd=lambda p:open(p,'rb').read() if os.path.isfile(p) else None;sha=lambda b:hashlib.sha256(b).hexdigest()
a,b=(json.load(open(x+'stage.json')) for x in(A,B));bases={}
if os.path.isdir(O): shutil.rmtree(O)
for p in sorted(set(a['bases'])|set(b['bases'])):
    live=rd(R+p);x,y=rd(A+'tree/'+p),rd(B+'tree/'+p)
    for s in(a,b):
        if p in s['bases'] and s['bases'][p]!=(sha(live) if live is not None else None): print('BASE OLD',p[-70:])
    if x is not None and y is not None:
        fs=[]
        for t in(x,live,y): f=tempfile.NamedTemporaryFile(delete=False);f.write(t);f.close();fs.append(f.name)
        r=subprocess.run(['git','merge-file','-p',*fs],capture_output=True,cwd='/');print('merge',r.returncode,p[-70:]);out=r.stdout
    else: out=x if x is not None else y
    os.makedirs(os.path.dirname(O+'tree/'+p),exist_ok=True);open(O+'tree/'+p,'wb').write(out);bases[p]=sha(live) if live is not None else None
json.dump({"version":1,"id":"marker-and-rebuild-joined","lane":"agent","title":"A published install needs its marker; dependencies are built again after a package.json change (both joined)","bases":bases,"deletes":sorted(set(a['deletes'])|set(b['deletes']))},open(O+'stage.json','w'),ensure_ascii=False,indent=1);print(len(bases),'files')
for p in bases: print(p[-110:])

# Check form: the join on top of the fence owner's stage, which lands first.
F=S+'producer-knows-the-fence-stage/';C=S+'marker-and-rebuild-CHECK-stage/';fb=json.load(open(F+'stage.json'))['bases'];cb=dict(bases)
if os.path.isdir(C): shutil.rmtree(C)
shutil.copytree(O+'tree',C+'tree')
for p,b in fb.items():
    live=rd(R+p);y=rd(F+'tree/'+p);x=rd(C+'tree/'+p)
    if b!=(sha(live) if live is not None else None): print('FENCE BASE OLD',p[-60:])
    if x is not None:
        fs=[]
        for t in(x,live,y): f=tempfile.NamedTemporaryFile(delete=False);f.write(t);f.close();fs.append(f.name)
        r=subprocess.run(['git','merge-file','-p',*fs],capture_output=True,cwd='/');print('fence merge',r.returncode,p[-60:]);y=r.stdout
    os.makedirs(os.path.dirname(C+'tree/'+p),exist_ok=True);open(C+'tree/'+p,'wb').write(y);cb[p]=sha(live) if live is not None else None
json.dump({"version":1,"id":"marker-and-rebuild-CHECK","lane":"agent","title":"Check only, never land: the joined dependency stages on producer-knows-the-fence-stage","bases":cb,"deletes":[]},open(C+'stage.json','w'),ensure_ascii=False,indent=1);print(len(cb),'files in the check form')

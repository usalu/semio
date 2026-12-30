"""🔗️ Puts cargo-discovery-error-stage on live's present text (three-way merge, content unchanged) as cargo-discovery-error-2-stage; the old stage stays as it is."""
import json,os,hashlib,subprocess,tempfile
R='/Users/ueli/Documents/semio/';X=os.path.expanduser('~/.local/share/semio/');S=X+'cargo-discovery-error-stage/';O=X+'cargo-discovery-error-2-stage/';G='/Users/Shared/semio-store/v1/blobs/'
d=json.load(open(S+'stage.json'));bases={}
for p,b in d['bases'].items():
    fs=[]
    for t in(open(S+'tree/'+p,'rb').read(),open(G+b[:2]+'/'+b,'rb').read(),open(R+p,'rb').read()):
        f=tempfile.NamedTemporaryFile(delete=False);f.write(t);f.close();fs.append(f.name)
    r=subprocess.run(['git','merge-file','-p',*fs],capture_output=True,cwd='/');live=open(R+p,'rb').read();print('merge',r.returncode,p[-60:])
    if p.endswith('.json'): json.loads(r.stdout)
    os.makedirs(os.path.dirname(O+'tree/'+p),exist_ok=True);open(O+'tree/'+p,'wb').write(r.stdout);bases[p]=hashlib.sha256(live).hexdigest()
json.dump({**d,'id':'cargo-discovery-error-2','bases':bases},open(O+'stage.json','w'),ensure_ascii=False,indent=1)

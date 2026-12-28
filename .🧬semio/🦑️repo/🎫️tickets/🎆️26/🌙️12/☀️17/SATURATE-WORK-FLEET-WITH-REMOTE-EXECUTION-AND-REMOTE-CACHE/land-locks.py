"""🔐️ Splits a stage of Cargo.lock files into `<name>-clean-stage` (only gains packages of our own, no external change, base equals live) and the rest, which it names with the reason; the pair merged into `retained-tree-content` on 27 Dec counts as explained. Usage: land-locks.py <stage> [--explained=<prefix of packages that may go>]…; exit 0 when a clean stage was written."""
import json,os,re,sys,hashlib,shutil
S=os.path.expanduser('~/.local/share/semio/');n=sys.argv[1];A=S+n+'/';c=n[:-6]+'-clean-stage';B=S+c+'/';j=json.load(open(A+'stage.json'));keep={};gain=0;OKAY=[a[12:] for a in sys.argv[2:] if a.startswith('--explained=')];PAIR={'semio-ui-retained-tree-canvas-content','semio-ui-retained-tree-paint-content'}
ext=lambda t:{m.groups() for m in re.finditer(r'\[\[package\]\]\nname = "([^"]+)"\nversion = "([^"]+)"\nsource = "([^"]+)"(?:\nchecksum = "([^"]+)")?',t)}
own=lambda t:{m[1] for m in re.finditer(r'\[\[package\]\]\nname = "([^"]+)"\nversion = "[^"]+"\n(?!source)',t)}
if os.path.exists(B) or j.get('deletes'):sys.exit('STOP: clean stage exists or the stage deletes')
for p,v in j['bases'].items():
    v=v if isinstance(v,str) else (v or {}).get('sha256');b=open(p,'rb').read();o=b.decode();t=open(A+'tree/'+p,encoding='utf8').read();lost=own(o)-own(t);new=own(t);lost-=PAIR if PAIR<=lost and 'semio-ui-retained-tree-content' in new else set();lost={x for x in lost if not any(x.startswith(e) for e in OKAY)};why=('not a lock' if not p.endswith('/Cargo.lock') else 'base moved' if hashlib.sha256(b).hexdigest()!=v else 'EXTERNAL '+str(sorted(ext(o)^ext(t))[:3]) if ext(o)!=ext(t) else 'loses %d: %s'%(len(lost),sorted(lost)[:4]) if lost else '')
    if why:print('WAITS',p[-80:-11],why);continue
    keep[p]=j['bases'][p];gain+=len(own(t)-own(o));os.makedirs(os.path.dirname(B+'tree/'+p),exist_ok=True);shutil.copyfile(A+'tree/'+p,B+'tree/'+p)
if not keep:sys.exit('nothing clean')
json.dump({'version':1,'id':c,'lane':'main','title':'Locks that only gain packages of our own','bases':keep,'deletes':[]},open(B+'stage.json','w'),ensure_ascii=False,indent=1);print(len(keep),'clean, gain',gain,'->',c)

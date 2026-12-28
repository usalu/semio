"""🔌️ Checks or takes back the overlay pool on live. `check`: does live hold the bases of the stage (ready to apply)? `state`: which files are the stage's, the base's or something else? `off`: puts every file back to its base, but only when all of them still hold the stage's bytes; new files are removed; one foreign change stops everything before the first write. Usage: python3 -I pool-off.py check|state|off <stage>"""
import hashlib,json,os,sys,tempfile
R='/Users/ueli/Documents/semio/';mode,stage=sys.argv[1:3];S=os.path.expanduser('~/.local/share/semio/')+stage+'/';d=json.load(open(S+'stage.json'))
rd=lambda p:open(p,'rb').read() if os.path.isfile(p) else None
sha=lambda b:None if b is None else hashlib.sha256(b).hexdigest()
rows=[(p,h,sha(rd(R+p)),sha(rd(S+'tree/'+p))) for p,h in d['bases'].items()]
kind=lambda h,l,t:'stage' if l==t else 'base' if l==h else 'other'
if mode in('check','state'):
    for p,h,l,t in rows:
        k=kind(h,l,t)
        if mode=='state' or k!='base': print(k,p.split('🏗️build/')[-1])
    n=sum(kind(h,l,t)=='base' for _,h,l,t in rows);print(f'{n} of {len(rows)} files on live equal the base of {stage}');sys.exit(0 if n==len(rows) else 1)
bad=[p for p,h,l,t in rows if kind(h,l,t)!='stage']
if bad: sys.exit('nothing changed; not the bytes of the stage on live: '+', '.join(bad))
for p,h,_,_ in rows:
    b=None if h is None else rd(S+'base/'+h)
    if h and sha(b)!=h: sys.exit('nothing changed; base missing: '+p)
for p,h,_,_ in rows:
    if h is None: os.unlink(R+p);continue
    m=os.stat(R+p).st_mode;f,t=tempfile.mkstemp(dir=os.path.dirname(R+p));os.write(f,rd(S+'base/'+h));os.close(f);os.chmod(t,m);os.replace(t,R+p)
print('put back',len(rows),'files')

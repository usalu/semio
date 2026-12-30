"""🤝 Joins two rival texts of one path: the older common text is the newest version in the journals before the replaced one; `git merge-file` joins, a conflict stops. usage: rival-join.py <new sha> <replaced sha> <stage> [--write]"""
import glob,json,os,subprocess,sys,time,hashlib,tempfile
os.chdir('/Users/ueli/Documents/semio');new,old,stage=sys.argv[1:4]
def blob(h):
    g=glob.glob('/Users/Shared/semio-store/v1/blobs/'+h[:2]+'/'+h+'*');d=open(g[0],'rb').read()
    return subprocess.run(['zstd','-dcq',g[0]],capture_output=True).stdout if d[:4]==b'\x28\xb5\x2f\xfd' else d
rows=[];path=None
for n in (0,1):
    for d in glob.glob('/Users/Shared/semio-store/v1/origins/g1-*/segments'):
        for e in sorted((e for e in os.scandir(d) if e.is_file() and time.time()-e.stat().st_mtime<(4e4 if n==0 else 12e5)),key=lambda e:e.name):
            k=('"path":"'+path+'"').encode() if path else new.encode()
            with open(e.path,'rb') as f:t=f.read()
            if k not in t:continue
            for l in t.split(b'\n'):
                if k in l:
                    try:r=json.loads(l)
                    except Exception:continue
                    if n==0 and str(r.get('sha256','')).startswith(new):path=r['path']
                    elif n==1 and r.get('path')==path:rows.append((str(r['hlc']),str(r.get('sha256')),str(r.get('base')),d.split('/')[-2],r.get('operation')))
    if not path:sys.exit('path not found')
rows=sorted(set(rows));at=[i for i,r in enumerate(rows) if r[1].startswith(old)];b=rows[at[-1]][2] if at else None
print(path[-110:]);[print('  ',time.strftime('%m-%d %T',time.localtime(int(r[0].split('-')[0])/1000)),r[3],r[1][:10],'base',r[2][:10]) for r in rows[-6:]]
chain=[];q=old
while q and len(chain)<60:
    k=[r for r in rows if r[1].startswith(q)]
    if not k:chain.append(q);break
    chain.append(k[-1][1]);q=k[-1][2] if k[-1][2] not in chain else None
nb=[r[2] for r in rows if r[1].startswith(new)][-1]
if nb in chain:b=nb
while nb not in chain and b and any(r[1]==b and r[3]==rows[at[-1]][3] and int(rows[at[-1]][0].split('-')[0])-int(r[0].split('-')[0])<72e5 for r in rows) :
    i=[i for i,r in enumerate(rows) if r[1]==b][-1];b=rows[i][2]
if (not b or b=='None') and at and rows[at[-1]][3]!='g1-server':
    W=lambda h:blob(h).decode('utf8','replace').split('\n');N=W([r[1] for r in rows if r[1].startswith(new)][-1]);c=[]
    for h in dict.fromkeys(r[1] for r in rows if r[0]<rows[at[-1]][0] and r[4]=='put' and not r[1].startswith((new,old))):
        try:x=W(h)
        except Exception:continue
        c.append((len(set(x)^set(N)),h,len(set(x))))
    if c:
        s,h,z=min(c,key=lambda x:x[0]);print('nearest earlier text',h[:10],'differs in',s,'of',z,'lines')
        if s<=max(20,z//4):b=h
if not b or b=='None':sys.exit('no common text found')
T=tempfile.mkdtemp();A,O,B=[T+'/'+x for x in 'aob'];open(A,'wb').write(blob(new));open(O,'wb').write(blob(b));open(B,'wb').write(blob(old))
r=subprocess.run(['git','merge-file','-p','--diff3',A,O,B],capture_output=True);m=r.stdout;print('common',b[:10],'conflicts',r.returncode)
live=open(path,'rb').read() if os.path.exists(path) else b'';print('live is','the new one' if live==open(A,'rb').read() else 'the replaced one' if live==open(B,'rb').read() else 'another')
L=lambda x:set(x.decode('utf8','replace').split('\n'));[print('   gone:',x[:200]) for x in (lambda s:[y for y in open(B,'rb').read().decode('utf8','replace').split('\n') if y not in s][:6])(set(m.decode('utf8','replace').split('\n')))];print('of the replaced text missing in the join:',len(L(open(B,'rb').read())-L(m)),'of the new one:',len(L(open(A,'rb').read())-L(m)))
if r.returncode:
    c=m.decode('utf8','replace').split('\n');s=[i for i,x in enumerate(c) if x.startswith('<<<<<<<')];[print('\n'.join(c[i:i+26])[:1500]) for i in s[:3]];sys.exit(2)
if '--write' in sys.argv and (live in (open(A,'rb').read(),open(B,'rb').read()) or hashlib.sha256(live).hexdigest() in [b,*chain]):
    S=os.path.expanduser('~/.local/share/semio/'+stage+'/');os.makedirs(os.path.dirname(S+'tree/'+path),exist_ok=True);open(S+'tree/'+path,'wb').write(m)
    json.dump({'version':1,'id':stage,'lane':'agent','title':'two rival texts of one path joined','bases':{path:hashlib.sha256(live).hexdigest()}},open(S+'stage.json','w'),ensure_ascii=False,indent=1);print('stage written')

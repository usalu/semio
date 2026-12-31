"""🔄️ Brings a folder of crate-folder.py up to live's text: compares every file by size and time (a laid copy keeps both), then by content, and copies what differs one by one; names files that live no longer has, and files that are new on live since the folder was laid beside sources it holds (.rs, .json, .toml), which are brought along. With --lock=<workspace>=<file> that lock is laid last, after its sha256 matched --sha=. Changes nothing on live. Usage, from the checkout root: nice -n 19 python3 -I bring-a-laid-folder-up-to-live.py <folder> [--lock=<workspace folder>=<Cargo.lock> --sha=<sha256>]"""
import hashlib,os,shutil,sys,time
O=sys.argv[1].rstrip('/');assert os.path.isfile(O+'/📋️build-owners.json') and not os.path.realpath(O).startswith(os.getcwd());o={a.split('=',1)[0]:a.split('=',1)[1] for a in sys.argv[2:]};born=os.stat(O+'/📋️build-owners.json').st_ctime;sha=lambda p:hashlib.sha256(open(p,'rb').read()).hexdigest()
lock=o.get('--lock','=').split('=',1);keep=os.path.normpath(lock[0]+'/Cargo.lock') if lock[1] else None;n=0;changed=[];gone=[];new=[];dirs=set()
for d,_,f in os.walk(O):
    r=os.path.relpath(d,O)
    if any(x.endswith('.rs') for x in f):dirs.add(r)
    for x in f:
        p=os.path.normpath(os.path.join(r,x));n+=1
        if p==keep:continue
        if not os.path.exists(p):gone.append(p);continue
        a,b=os.stat(O+'/'+p),os.stat(p)
        if (a.st_size,int(a.st_mtime))!=(b.st_size,int(b.st_mtime)) and sha(O+'/'+p)!=sha(p):changed.append(p)
for r in dirs:
    if not os.path.isdir(r):continue
    for x in os.scandir(r):
        if x.is_file() and x.name.endswith(('.rs','.json','.toml')) and max(x.stat().st_mtime,x.stat().st_ctime)>born-900 and not os.path.exists(os.path.join(O,r,x.name)):new.append(os.path.normpath(os.path.join(r,x.name)))
for p in changed+new:
    os.makedirs(os.path.dirname(O+'/'+p),exist_ok=True);shutil.copyfile(p,O+'/'+p+'.new');os.replace(O+'/'+p+'.new',O+'/'+p)
print(time.strftime('%H:%M:%S'),n,'files looked at | changed',len(changed),'| new beside sources',len(new),'| no longer on live',len(gone))
for k,v in(('changed',changed),('new',new),('gone',gone)):
    for p in v[:14]:print(' ',k,p[-120:])
if keep:
    assert sha(lock[1])==o['--sha'],'the lock is another one';shutil.copyfile(lock[1],O+'/'+keep);assert sha(O+'/'+keep)==o['--sha'];print('lock laid:',keep)

"""📦️ Makes one stage out of a `bring-<m>` list: every new file and clean edit whose path contains one of the words, with live's text as base. Checks each text and live again first. Held files of the same folders are named in `held.json` beside it, the lock files to be made anew in `locks.json`. Never touches live. Usage: bring-package.py <m08> <name> <word> [word…] [--without <word>]"""
import collections,hashlib,json,os,shutil,sys,time
U=os.path.expanduser('~/.local/share/semio/unsealed-2026-12-29/');R='/Users/ueli/Documents/semio/';A=sys.argv[1:];no=[]
while '--without' in A: i=A.index('--without');no.append(A[i+1]);del A[i:i+2]
m,n,W=A[0],A[1],A[2:];ok=lambda p:any(w in p for w in W) and not any(w in p for w in no);s=os.path.expanduser(f'~/.local/share/semio/{m}-bring-{n}-stage')
if os.path.exists(s): sys.exit('exists already: '+s)
L={k:[e for e in json.load(open(U+f'bring-{m}/{k}.json')) if ok(e['path'])] for k in 'abcx'};b={};c=collections.Counter()
sha=lambda f:hashlib.sha256(open(f,'rb').read()).hexdigest() if os.path.isfile(f) else None
guard=('/🥾️entry/','/🧷️sidecars/','✋️holds/','🔁️replica/')
for k in 'ab':
    for e in L[k]:
        p=e['path'];l=sha(R+p)
        if any(g in p for g in guard): c['sync program, sidecar or hold: left out, needs the user']+=1;e['reason']='sync program, sidecar or hold';L['c'].append(e);continue
        if l!=e['live']: c['live moved: left out']+=1;e['reason']='live moved since the list';L['c'].append(e);continue
        if sha(e['text'])!=e['sha256']: c['text damaged: left out']+=1;continue
        d=s+'/tree/'+p;os.makedirs(os.path.dirname(d),exist_ok=True);shutil.copyfile(e['text'],d);b[p]=l;c['new' if l is None else 'edit']+=1
os.makedirs(s,exist_ok=True);json.dump({"version":1,"id":os.path.basename(s),"lane":"agent","title":f"Unsent work of g1-{m}: {n}","bases":b,"deletes":[]},open(s+'/stage.json','w'),ensure_ascii=False,indent=1);json.dump(L['c'],open(s+'/held.json','w'),ensure_ascii=False,indent=0);json.dump([e['path'] for e in L['x']],open(s+'/locks.json','w'),ensure_ascii=False)
print(time.strftime('%T'),os.path.basename(s),len(b),'files',dict(c),'| held beside it',len(L['c']),dict(collections.Counter(e['reason'][:44] for e in L['c'])),'| lock files or generated',len(L['x']))

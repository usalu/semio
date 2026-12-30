"""🧯️ Saves m01's unsent work in small parts while its disk is nearly full: files not on live or of another size first, small ones first, then those of equal size; before each part it asks m01 for its free space and stops below 0.45 GiB, because the gate keeps a copy of every answer there. Reads m01 only."""
import json,os,subprocess,sys,time
S=os.path.expanduser('~/.local/share/semio/');R='/Users/ueli/Documents/semio/';T=os.path.dirname(os.path.abspath(__file__));D=S+'m01-unpublished-parts-2026-12-29/';os.makedirs(D,exist_ok=True)
env={**os.environ,'SEMIO_REPO_SELF_REINSTALL':'off'};say=lambda *a:print(time.strftime('%H:%M:%S'),*a,flush=True)
def free():
    for _ in range(4):
        try:
            t=subprocess.run(['repo','fleet','mesh','call','g1-m01','status','--json','--language=en'],capture_output=True,text=True,timeout=70,env=env,cwd=R).stdout;return json.JSONDecoder().raw_decode(t[t.index('{"'):])[0]['result']['diskFreeBytes']/2**30
        except Exception: time.sleep(5)
    return None
A=json.load(open(S+'m01-part-A.json'))['files'];B=json.load(open(S+'m01-part-B.json'))['files']
def rank(p,s):
    try: return 1 if os.stat(R+p).st_size==s else 0
    except OSError: return 0
rows=sorted(((rank(p,s) if p in A else 2,s,p,w) for X in(A,B) for p,(s,w) in X.items() if s<=1048576));say('order 0/1/2:',[(k,sum(r[0]==k for r in rows),round(sum(r[1] for r in rows if r[0]==k)/1e6,1)) for k in(0,1,2)],'files, MB')
parts=[];cur=[];w=0
for r in rows:
    if cur and (w+r[1]>12e6 or len(cur)>=1500 or r[0]!=cur[-1][0]): parts.append(cur);cur=[];w=0
    cur.append(r);w+=r[1]
if cur: parts.append(cur)
say(len(parts),'parts')
for i,part in enumerate(parts):
    done=D+f'part-{i:03d}.done'
    if os.path.exists(done): continue
    g=free();say('m01 free',g and round(g,2),'GiB; part',i,'order',part[0][0],len(part),'files',round(sum(r[1] for r in part)/1e6,1),'MB')
    if g is None or g<0.45: say('STOPPED: too little free space on m01 or no answer');sys.exit(3)
    walk=D+f'walk-{i:03d}.json';json.dump({"dirs":[],"files":{r[2]:[r[1],r[3]] for r in part},"other":[],"errors":[],"left":{}},open(walk,'w'),ensure_ascii=False)
    d=D+f'{i:03d}/';e={**env,'WALK':walk,'ORDER':'0,1,2'};r=subprocess.run(['nice','-n','5',sys.executable,'-I',T+'/worker-unpublished-side-by-side.py','g1-m01','',d],env=e,cwd=R,capture_output=True,text=True)
    say('part',i,'exit',r.returncode,(r.stdout.strip().split('\n') or [''])[-2:],r.stderr[-200:])
    if r.returncode==0: open(done,'w').close()
say('all parts through')

"""🔔️ Rings when a file that machines install or start by themselves leaves a machine without a landing: reads the new lines of every machine's journal in the store, compares each such file of the hub with the hub's own record of landings, writes one line per case and ends. It keeps its reading position, so a new start misses nothing. Reads only, except its own position and log.
Usage: self-installing-bell.py <hours> [--state=<folder>] | --back=<hours> (prints the cases of the last hours and ends)"""
import json,os,re,sys,time
S='/Users/Shared/semio-store/v1/origins/';R='/Users/ueli/Documents/semio/';HUB='g1-server';A=[x for x in sys.argv[1:] if not x.startswith('--')];O=dict(x[2:].split('=',1) for x in sys.argv[1:] if x.startswith('--'))
D=O.get('state',os.path.expanduser('~/.local/share/semio/self-installing-bell'));W='🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/'
FOLDERS=(W+'🧷️sidecars/🕸️mesh/',W+'🥾️entry/',W+'🧷️sidecars/🚑️healer/');FILES=('🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/✋️holds/🔣️holds.json','🧰️framework/🔨️modules/🏃️process/🆓️free-space/📖️statfs-reader/🟨️.mjs')
def watched(p):return p in FILES or p.startswith(FOLDERS) and not re.search(r'🧪️tests/|📦️packages/|\.rs$|\.d\.mts$|\.py$|\.feature$',p)
def segments(o):
    try:return sorted(n for n in os.listdir(S+o+'/segments') if n.endswith('.jsonl') and not n.startswith('._'))
    except OSError:return []
def origins():return [o for o in sorted(os.listdir(S)) if not o.startswith('._') and os.path.isdir(S+o+'/segments')]
def rows(o,name,at):
    with open(f'{S}{o}/segments/{name}','rb') as f:
        f.seek(at);b=f.read()
    end=b.rfind(b'\n')+1;out=[]
    for l in b[:end].split(b'\n'):
        if b'path' not in l:continue
        try:d=json.loads(l)
        except ValueError:continue
        if watched(d.get('path') or ''):out.append(d)
    return out,at+end
def landed(path,sha):
    base=os.path.expanduser('~/.local/share/semio/')
    for n in os.listdir(base):
        if '-rollback-' not in n:continue
        t=base+n.split('-rollback-')[0]+'/tree/'+path
        try:
            import hashlib
            if hashlib.sha256(open(t,'rb').read()).hexdigest()==sha:return n.split('-rollback-')[0]
        except OSError:pass
    return None
def say(o,d):
    at=time.strftime('%d.%m %H:%M:%S',time.localtime(int(d['hlc'].split('-')[0])/1000));who=landed(d['path'],d.get('sha256')) if o==HUB else None
    return None if who else f"{at} {o} {d.get('op') or d.get('kind')} {str(d.get('sha256'))[:12]} over {str(d.get('base'))[:12]} {d['path'].split('🔁️replica/')[-1]}"
if 'back' in O:
    since=(time.time()-3600*float(O['back']))*1000
    for o in origins():
        for n in segments(o):
            if os.path.getmtime(f'{S}{o}/segments/{n}')*1000<since:continue
            for d in rows(o,n,0)[0]:
                if int(d['hlc'].split('-')[0])>=since:
                    l=say(o,d);print(l) if l else None
    sys.exit(0)
os.makedirs(D,exist_ok=True);P=D+'/position.json'
try:pos=json.load(open(P))
except (OSError,ValueError):pos={o:[segments(o)[-1],os.path.getsize(f'{S}{o}/segments/{segments(o)[-1]}')] for o in origins() if segments(o)}
end=time.time()+3600*float(A[0]);print('watching',len(pos),'machines since',time.strftime('%T'),flush=True)
while time.time()<end:
    rung=[]
    for o in origins():
        names=segments(o)
        if not names:continue
        name,at=pos.get(o) or [names[0],0]
        for n in [n for n in names if n>=name]:
            try:found,to=rows(o,n,at if n==name else 0)
            except OSError:break
            pos[o]=[n,to];rung+=[l for l in (say(o,d) for d in found) if l]
    with open(P+'.tmp','w') as f:json.dump(pos,f)
    os.replace(P+'.tmp',P)
    if rung:
        with open(D+'/log.txt','a') as f:f.write('\n'.join(rung)+'\n')
        print('\n'.join(rung),flush=True);sys.exit(1)
    time.sleep(15)
print('quiet end')

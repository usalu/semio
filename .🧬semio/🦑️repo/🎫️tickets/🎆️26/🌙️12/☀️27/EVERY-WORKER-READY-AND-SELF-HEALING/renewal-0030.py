"""🔧️ After a landing: waits until its last file is on live, then watches for an hour how each worker promotes the tools, and names failures and ended workspace runs. Reads published records only. Usage: renewal-0030.py <stage>..."""
import json,os,sys,time,hashlib
sys.path.insert(0,os.path.join(os.path.dirname(os.path.abspath(__file__)),'../FAST-LANDINGS-AND-TESTS'));import macs
S='/Users/Shared/semio-store/v1/origins/';X=os.path.expanduser('~/.local/share/semio/');R='/Users/ueli/Documents/semio/';W=macs.asked();say=lambda *a:print(time.strftime('%H:%M:%S'),*a,flush=True)
sha=lambda p:hashlib.sha256(open(p,'rb').read()).hexdigest() if os.path.isfile(p) else None
def landed(s):
    b=json.load(open(X+s+'/stage.json'))['bases'];return all(sha(R+p)==sha(X+s+'/tree/'+p) for p in b)
todo=list(sys.argv[1:]);end=time.time()+3*3600
while todo and time.time()<end:
    for s in list(todo):
        if landed(s): say('on live:',s);todo.remove(s)
    time.sleep(20)
if todo: say('never landed:',*todo);sys.exit(1)
L=time.time();first={};seen={};runs=set();end=L+3600
while time.time()<end:
    for o in W:
        try:
            v=json.load(open(S+f'g1-{o}/serving.json'));r=v['verdict'];k=(r['reason'],r['detail'][:8],'waiting' if 'waiting for the rest' in r['en'] else 'failed' if 'failed' in r['en'] or 'not promoted' in r['en'] else '')
            if seen.get(o)!=k:
                seen[o]=k;say(o,*k,r['en'].split('(',2)[-1][:260] if k[2] else '')
                if k[0]!='sealed' and o not in first: first[o]=None
                if k[0]=='sealed' and o in first and first[o] is None: first[o]=round((time.time()-L)/60,1)
            for x in json.load(open(S+f'g1-{o}/ready-timings.json'))['runs']:
                q=(o,x['stage'],x['endedMs'])
                if x['stage'] in('workspace','dependencies') and x['endedMs']/1000>L and q not in runs: runs.add(q);say(o,'RUN',x['stage'],x['outcome'],x['seconds'],'s')
        except Exception: pass
    if len([1 for o in W if first.get(o)])>=len(W)-1: break
    time.sleep(20)
say('renewed after minutes:',{o:first.get(o) for o in W});say('not renewed:',[o for o in W if not first.get(o)],{o:seen.get(o) for o in W if not first.get(o)})

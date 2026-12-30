"""🔏️ Proves whether the version a machine runs holds a file as it is on live: reads the small `current.json` of each implementation group there and looks for the same digest among the hub's stored versions, whose source list names every file with its checksum. Also asks whether the machine's content store holds the file. Usage: sealed-holds.py <m17,m20> <path>"""
import os;os.environ['SEMIO_REPO_SELF_REINSTALL']='off'
import glob,hashlib,json,subprocess,sys,time
from concurrent.futures import ThreadPoolExecutor
R='/Users/ueli/Documents/semio/';B='.🧬semio/🦑️repo/⚡️cache/implementation';M=sys.argv[1].split(',');P=sys.argv[2];W=hashlib.sha256(open(R+P,'rb').read()).hexdigest();G=sorted(d for d in os.listdir(R+B) if len(d)==16)
def call(m,v,q):
    o=subprocess.run(['repo','fleet','mesh','call','g1-'+m,v,'--json','--language=en','--input=-'],input=json.dumps(q,ensure_ascii=False).encode(),capture_output=True,timeout=50,cwd=R).stdout.decode(errors='replace');return json.JSONDecoder().raw_decode(o[o.index('{"ok"'):])[0]['result']['rows']
import base64
def ask(m):
    try:return call(m,'read',{'paths':[f'{B}/{g}/current.json' for g in G]}),call(m,'listing',{'dirs':[f'{B}/contents/{W[:2]}',f'{B}/contents']})
    except Exception as e:return type(e).__name__,None
print('checksum on live',W[:12]);seen={}
def holds(g,d):
    if (g,d) not in seen:
        f=f'{R}{B}/{g}/{d}.json'
        if not os.path.exists(f):seen[g,d]=None
        else:
            r=False;tail=b''
            with open(f,'rb') as h:
                while b:=h.read(1<<20):
                    if W.encode() in tail+b:r=True;break
                    tail=b[-64:]
            seen[g,d]=r
    return seen[g,d]
with ThreadPoolExecutor(3) as x:
    for m,(r,l) in zip(M,x.map(ask,M)):
        if l is None:print(m,'no answer',r);continue
        print(m,'content stored there:',any(W[2:] in e[0] or W in e[0] for y in l for e in y.get('entries') or []))
        for g,y in zip(G,r):
            if 'base64' not in y:continue
            c=json.loads(base64.b64decode(y['base64']));d=c.get('digest') or c.get('current') or '';h=holds(g,d);print('  ',g,time.strftime('%H:%M:%S',time.localtime(y['mtimeMs']/1000)),d[:10],str(c.get('entry') or '')[-46:],{True:'HOLDS IT',False:'does not hold it',None:'version unknown on the hub'}[h])

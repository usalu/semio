"""📦️ Watches the shared install store after the landing of install-publish-without-prune-stage: every new manifest with its publisher, the free space, and which workers hold the new text of the publisher. Reads only. Usage: publishers-watch.py <sha256 of the new 📦️install/🟦️.ts> [minutes]"""
import json,os,subprocess,sys,time
from concurrent.futures import ThreadPoolExecutor
os.environ['SEMIO_REPO_SELF_REINSTALL']='off';want=sys.argv[1];end=time.time()+60*float(sys.argv[2] if len(sys.argv)>2 else 40);D='/Users/Shared/semio-store/v1/fleet/install/';O='/Users/Shared/semio-store/v1/origins/'
F='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/📦️install/🟦️.ts';M=['g1-m%02d'%i for i in(1,2,3,6,7,8,10,11,14,15,16,17,18,20,21,22)];have={};seen={};start=time.time();say=lambda *a:print(time.strftime('%T'),*a,flush=True)
def ask(m):
    try:
        o=subprocess.run(['repo','fleet','mesh','call',m,'read','--json','--language=en','--input='+json.dumps({'paths':[F]},ensure_ascii=False)],capture_output=True,text=True,timeout=50).stdout;r=json.loads(o[o.index('{'):]);return m,r['result']['rows'][0].get('sha256')
    except Exception:return m,None
while time.time()<end:
    for n in os.listdir(D):
        if n.startswith('._') or not n.endswith('.json'):continue
        try:j=json.load(open(D+n))
        except Exception:continue
        k=(n,j['createdAtMs'])
        if k not in seen:
            seen[k]=1
            if j['createdAtMs']/1000>start-5:p=j['publisher']['origin'];say('PUBLISHED by',p,n[:14],round(j['index']['packedBytes']/1e6),'MB; text on that worker','new' if p in have else 'old or not asked')
    todo=[m for m in M if m not in have]
    if todo:
        with ThreadPoolExecutor(8) as x:
            for m,h in x.map(ask,todo):
                if h==want:have[m]=time.time();say('new text on',m)
    s=os.statvfs('/Users/Shared');g=s.f_bavail*s.f_frsize/2**30
    if int(time.time()/300)!=globals().get('q'):q=int(time.time()/300);say('free',round(g,1),'GiB; still old:',*[m[3:] for m in M if m not in have])
    time.sleep(30)
say('end; still old:',*[m for m in M if m not in have])

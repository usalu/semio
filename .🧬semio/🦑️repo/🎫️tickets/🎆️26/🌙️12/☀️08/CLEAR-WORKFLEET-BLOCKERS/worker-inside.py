import json,subprocess,sys,os,re
from concurrent.futures import ThreadPoolExecutor
G=os.path.expanduser('~/Library/Application Support/semio/fleet/mesh/mesh.mjs');B='/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun'
def one(o):
    try:t=subprocess.run([B,G,'call',o,'status'],capture_output=True,text=True,timeout=60).stdout;r=json.loads(t).get('result')
    except Exception as e:return f'{o} {type(e).__name__}'
    if not r:return f'{o} {t[:220]}'
    b=r.get('boot') or {};d=b.get('daemon') or {};f=b.get('facts') or {};x=f.get('beat') or {}
    a=None
    try:a=json.load(open(f'/Users/Shared/semio-store/v1/origins/{o}/activity.json'))
    except Exception:pass
    return f"{o} boot {r.get('bootVersion')} disk {round((r.get('diskFreeBytes') or 0)/2**30,1)} load {r.get('load')} pid {r.get('replicaPid')} | daemon {round((d.get('ageMs') or 0)/1000)}s alive {d.get('alive')} native {d.get('native')} turns {x.get('turns')} lag {round((x.get('lagMs') or 0)/1000)}s step {x.get('step') or x.get('activity')} | exits {b.get('exits')} gate {(b.get('gate') or {}).get('sha256','')[:8]} ck {(f.get('checkpoint') or {}).get('ageMs')} {f.get('resync')} | act {a and (a['stage'],a.get('done'),a.get('total'))}"
with ThreadPoolExecutor(8) as p:
    for l in p.map(one,sys.argv[1:]):print(l)

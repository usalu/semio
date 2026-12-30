"""🧱 What stands on m08 at the paths that wait in its queue: absent (folder there or not), the head's size already, or another text; and in which of our lists. Usage: m08-stuck.py <m08-waiting.py's json>"""
import collections,json,os,subprocess,sys,time
R='/Users/ueli/Documents/semio/';U=os.path.expanduser('~/.local/share/semio/unsealed-2026-12-29/');V=[o for o in json.load(open(sys.argv[1])) if not o[1].startswith('.git/')];L={e['path']:k for k in 'abcx' for e in json.load(open(U+f'bring-m08/{k}.json'))}
D=sorted({os.path.dirname(o[1]) for o in V});env={**os.environ,'SEMIO_REPO_SELF_REINSTALL':'off'}
t=subprocess.run(['repo','fleet','mesh','call','g1-m08','listing','--input=-','--json','--language=en'],input=json.dumps({'dirs':D},ensure_ascii=False).encode(),capture_output=True,timeout=120,env=env,cwd=R).stdout.decode();H={};X={}
for r in json.JSONDecoder().raw_decode(t[t.index('{"'):])[0]['result']['rows']:
    X[r['dir']]=r.get('entries')
    for n,k,z,w in r.get('entries') or []: H[r['dir']+'/'+n]=(k,z,w)
C=collections.Counter();E=collections.defaultdict(list)
for o in V:
    p=o[1];d=os.path.dirname(p);h=H.get(p);s=os.path.getsize('/Users/Shared/semio-store/v1/blobs/%s/%s'%(o[2][:2],o[2])) if os.path.isfile('/Users/Shared/semio-store/v1/blobs/%s/%s'%(o[2][:2],o[2])) else None
    c=('no answer for folder' if d not in X else 'absent, folder there' if not h and X[d] else 'absent, no folder' if not h else 'KIND '+h[0] if h[0]!='f' else 'head size already' if h[1]==s else 'another text',L.get(p,'not in lists'));C[c]+=1;E[c].append((p[-100:],h and (h[1],time.strftime('%d. %H:%M',time.localtime(h[2]/1000))),s))
print(time.strftime('%T'));[print('  ',n,k,E[k][:2]) for k,n in C.most_common()]

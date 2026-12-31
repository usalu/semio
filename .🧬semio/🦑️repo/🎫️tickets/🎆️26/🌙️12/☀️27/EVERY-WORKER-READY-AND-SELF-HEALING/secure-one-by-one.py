"""🧺️ Fetches to the hub the set-aside texts that `secure-set-aside.py` could not take in bundles: one round per call through the read-only verb `lost`, checked by checksum. A private key is never written: such a text is named only by its path. Reads the machines only. Usage: secure-one-by-one.py <11> [<02>…]"""
import base64,hashlib,json,os,subprocess,sys,time
def ask(m,q):
    try:r=subprocess.run(['repo','fleet','mesh','call','g1-m'+m,'lost','--json','--input='+json.dumps(q)],capture_output=True,text=True,timeout=150,env={**os.environ,'SEMIO_LANGUAGE':'en'});return json.JSONDecoder().raw_decode(r.stdout[r.stdout.find('{'):])[0]
    except (ValueError,subprocess.TimeoutExpired) as e:return {'ok':False,'why':str(e)[:120]}
for m in sys.argv[1:]:
    O=os.path.expanduser(f'~/.local/share/semio/m{m}-set-aside-2026-12-31/');rows=json.load(open(O+'index.json'));miss={x['sha256']:x for x in rows if not os.path.exists(O+x['sha256'])};got=0
    for h,x in sorted(miss.items(),key=lambda i:i[1].get('bytes',0)):
        d=ask(m,{'op':'read','rounds':[x['round']]});r=(d.get('result') or {}).get('rows') or []
        t=next((base64.b64decode(y['base64']) for y in r if y.get('sha256')==h and 'base64' in y),None)
        if t is None:print('m'+m,'NOT READ',x['round'],x.get('bytes'),x['path'][-80:],str(d.get('why') or [{k:v for k,v in y.items() if k!='base64'} for y in r])[:200],flush=True);continue
        if hashlib.sha256(t).hexdigest()!=h:print('m'+m,'WRONG SUM',x['round']);continue
        if b'PRIVATE KEY-----' in t:print('m'+m,'private key, not kept:',x['path'][-80:]);continue
        with open(O+h+'.part','wb') as f:f.write(t)
        os.rename(O+h+'.part',O+h);got+=1
    print(time.strftime('%T'),'m'+m,'were missing',len(miss),'| fetched now',got,'| still missing',sum(not os.path.exists(O+x['sha256']) for x in rows),'of',len(rows),flush=True)

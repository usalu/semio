"""🧺️ Copies to the hub what the sync of one machine set aside since a moment (read-only verb `lost`: list, then read), checks each text by checksum and lists path, time, sender and texts. Writes only below ~/.local/share/semio/<m>-set-aside-2026-12-31. Usage: secure-set-aside.py <17> <since ms>"""
import base64,hashlib,json,os,subprocess,sys,time
m,since=sys.argv[1],int(sys.argv[2]);O=os.path.expanduser(f'~/.local/share/semio/m{m}-set-aside-2026-12-31/');os.makedirs(O,exist_ok=True)
def ask(q):
    r=subprocess.run(['repo','fleet','mesh','call','g1-m'+m,'lost','--json','--input='+json.dumps(q)],capture_output=True,text=True,timeout=110,env={**os.environ,'SEMIO_LANGUAGE':'en'})
    d=json.loads(r.stdout)
    if not d.get('ok'):raise SystemExit(str(d)[:300])
    return d['result']
rows=[];after=None
while 1:
    r=ask({'op':'list','sinceMs':since,'limit':400,**({'after':after} if after else {})});rows+=r['rows'];after=r.get('next')
    if not after:break
json.dump(rows,open(O+'index.json','w'),ensure_ascii=False,indent=0)
need=[x for x in rows if not os.path.exists(O+x['sha256'])];ids=[x['round'] for x in need];got=0
while ids:
    r=ask({'op':'read','rounds':ids[:12]});k=next(v for v in r.values() if isinstance(v,list) and v and isinstance(v[0],dict) and 'base64' in v[0]) if any(isinstance(v,list) and v and isinstance(v[0],dict) and 'base64' in v[0] for v in r.values()) else []
    if not k:print('no texts for',ids[:3],str(r)[:300]);ids=ids[12:];continue
    for x in k:
        if 'base64' not in x:print('WITHOUT TEXT',{a:b for a,b in x.items()});ids=[i for i in ids if i!=x.get('round')];continue
        b=base64.b64decode(x['base64']);h=hashlib.sha256(b).hexdigest();open(O+h,'wb').write(b);got+=1;ids=[i for i in ids if i!=x.get('round')]
json.dump(rows,open(O+'index.json','w'),ensure_ascii=False,indent=0)
print(time.strftime('%T'),'m'+m,'set aside',len(rows),'| now here',sum(os.path.exists(O+x['sha256']) for x in rows),'| read now',got)

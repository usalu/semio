"""reads the sealed tool lists of a worker through the mesh and looks for text of a stage"""
import json,os,subprocess,sys,hashlib,base64,glob,time
R=os.path.expanduser('~/Documents/semio/');H=os.path.expanduser('~/.local/share/semio/');B='.🧬semio/🦑️repo/⚡️cache/implementation/'
o=sys.argv[1];st=sys.argv[2];tree=H+st+'/tree/';b=json.load(open(H+st+'/stage.json'))['bases'];sha=lambda p:hashlib.sha256(open(p,'rb').read()).hexdigest() if os.path.exists(p) else None
mine={k:sha(tree+k) for k in b};live={k:sha(R+k) for k in b}
def read(paths):
    t=subprocess.run(['repo','fleet','mesh','call',o,'read','--input='+json.dumps({'paths':paths},ensure_ascii=False),'--json','--language=en'],capture_output=True,text=True,errors='replace',cwd=R,timeout=80).stdout
    r=json.loads(t[t.index('{'):]);r=(r.get('data') or r).get('result') or r;return {x['path']:x for x in r.get('files') or r.get('rows') or []},r.get('rest')
e=[os.path.basename(os.path.dirname(f)) for f in glob.glob(R+B+'*/current.json')]
c,_=read([B+x+'/current.json' for x in e]);d={}
for p,x in c.items():
    if x.get('base64'): d[p]=json.loads(base64.b64decode(x['base64']))
print(o,len(d),'tools; digests',sorted(v['digest'][:8] for v in d.values()),'promoted',sorted({time.strftime('%d. %H:%M',time.localtime(v['promotedAtMs']/1000)) for v in d.values()}))
q=[p.rsplit('/',1)[0]+'/'+v['digest']+'.json' for p,v in d.items()]
hub=[p for p in q if os.path.exists(R+p)];print('  same tool lists as on the hub:',len(hub),'of',len(q))
seen=set()
for p in q:
    if os.path.exists(R+p): t=json.load(open(R+p))
    else:
        g,_=read([p]);x=g.get(p) or {}
        if not x.get('base64'): print('  not readable',p[-30:],x.get('error'),x.get('bytes'));continue
        t=json.loads(base64.b64decode(x['base64']))
    f={x['path']:set(map(str,x.values())) for x in t['files']}
    for k in b:
        if k in f: seen.add((k[-46:],'STAGE' if mine[k] in f[k] else 'live' if live[k] in f[k] else 'other'))
    if any('🎟️booking' in k for k in f): print('  CONTAINS THE BOOKING MODULE:',str(t.get('entry'))[-40:])
print('  files of the stage in its tools:',sorted(seen))

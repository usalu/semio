import json,subprocess,base64,hashlib,sys,os
o=sys.argv[1]; S=sys.argv[2]; ps=[l for l in sys.stdin.read().splitlines() if l]; os.makedirs(S,exist_ok=True)
def call(ps):
    r=subprocess.run(['repo','--language=en','fleet','mesh','call',o,'read','--input='+json.dumps({"paths":ps},ensure_ascii=False),'--json'],capture_output=True,text=True)
    try: return json.loads(r.stdout)
    except Exception: return {'err':(r.stdout+r.stderr)[-300:]}
def walk(x):
    if isinstance(x,dict):
        if 'path' in x: yield x
        else:
            for v in x.values(): yield from walk(v)
    elif isinstance(x,list):
        for v in x: yield from walk(v)
for i,p in enumerate(ps):
    d=call([p]); f=list(walk(d))
    b=None
    for e in f:
        for k,v in e.items():
            if isinstance(v,str) and k not in('path','sha256'):
                try: c=base64.b64decode(v,validate=True)
                except Exception: continue
                if hashlib.sha256(c).hexdigest()==e.get('sha256'): b=c
    if b is None: print(i,'NONE',json.dumps(d,ensure_ascii=False)[:160],p[-60:]); continue
    open(f'{S}/{i:02d}','wb').write(b); cur=open(p,'rb').read() if os.path.isfile(p) else None
    print(i,len(b),'same' if cur==b else 'absent here' if cur is None else 'differs',p[-85:])

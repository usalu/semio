"""🧭️ Walks all relative imports from one file on one machine, with a stage laid over, and names what the imported modules lack. Exports in the middle of a line are missed: check each hit against the text. Reads only through the mesh. Usage: gaps-behind-a-stage.py <m11> <repo path>; the stage is set in ST."""
import json,os,subprocess,base64,re,posixpath,sys,hashlib
R=os.path.expanduser('~/.local/share/semio/');ST=R+'a-snapshot-lends-its-stage-and-names-its-claims-stage/tree/'
def read(m,ps):
  out={}
  for i in range(0,len(ps),25):
    r=subprocess.run(['repo','fleet','mesh','call','g1-'+m,'read','--json','--input='+json.dumps({'paths':ps[i:i+25]})],capture_output=True,text=True,timeout=100,env={**os.environ,'SEMIO_LANGUAGE':'en'})
    try:
      for x in json.loads(r.stdout)['result']['rows']:
        if x.get('base64') is not None:out[x['path']]=base64.b64decode(x['base64']).decode()
    except Exception as e:print('read failed',m,r.stdout[:200],r.stderr[-200:])
  return out
def names(t):
  n=set(re.findall(r'^export\s+(?:declare\s+)?(?:abstract\s+)?(?:async\s+)?(?:function\*?|const|let|type|interface|class|enum)\s+([A-Za-z0-9_$]+)',t,re.M))
  for g in re.findall(r'export\s+(?:type\s+)?\{([^}]*)\}',t):n|={x.split(' as ')[-1].replace('type ','').strip() for x in g.split(',')}
  return n,bool(re.search(r'export\s*\*\s*from',t))
def imps(p,t):
  for g,s in re.findall(r'(?:import|export)\s+(?:type\s+)?\{([^}]*)\}\s*from\s*"(\.[^"]+)"',t):
    yield posixpath.normpath(posixpath.join(posixpath.dirname(p),s)),[x.split(' as ')[0].strip() for x in g.split(',') if x.strip()]
h=lambda t:hashlib.sha256(t.encode()).hexdigest()[:8]

import time
m,p=sys.argv[1:3];T={};todo=[p];t0=time.time();MISS=set();over=0
while todo and len(T)<900 and time.time()-t0<500:
  got=read(m,todo[:75]);asked=todo[:75];todo=todo[75:]
  for q in asked:
    if q in got:
      T[q]=got[q]
      if os.path.exists(ST+q):T[q]=open(ST+q).read();over+=1
    else:MISS.add(q)
  for q in asked:
    if q in T:
      for r,_ in imps(q,T[q]):
        if r.endswith('.ts') and r not in T and r not in MISS and r not in todo:todo.append(r)
def ex(q,seen=()):
  if q not in T or q in seen:return set()
  n,_=names(T[q]);n=set(n)
  for s in re.findall(r'export\s*\*\s*from\s*"(\.[^"]+)"',T[q]):
    r=posixpath.normpath(posixpath.join(posixpath.dirname(q),s))
    if r not in T:
      g=read(m,[r]);T.update(g)
    n|=ex(r,(*seen,q))
  return n
own=[q for q in T if not os.path.exists(ST+q) and (not os.path.exists(q) or open(q).read()!=T[q])]
print('==',m,time.strftime('%T'),'files walked',len(T),'| left',len(todo),'| not readable/absent',len(MISS),'| overlay',over,'| own text',len(own))
for q in own:print('  own',h(T[q]),'live',h(open(q).read()) if os.path.exists(q) else 'absent',q[-105:])
bad={}
for q in list(T):
  for r,ns in imps(q,T[q]):
    if r in MISS:bad.setdefault((r,'<file>'),[]).append(q)
    elif r in T:
      e=ex(r)
      for n in ns:
        b=n.replace('type ','')
        if b and b not in e:bad.setdefault((r,b),[]).append(q)
for (r,b),qs in sorted(bad.items()):
  l=open(r).read() if os.path.exists(r) else ''
  print('  LACKS',b,'in',r[-100:],'| live has it:',b in names(l)[0] if l else 'file absent','| wanted by',len(qs),qs[0][-90:])

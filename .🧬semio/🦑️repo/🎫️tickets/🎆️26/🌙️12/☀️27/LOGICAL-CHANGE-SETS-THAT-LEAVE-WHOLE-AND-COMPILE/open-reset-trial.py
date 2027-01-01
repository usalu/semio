#!/usr/bin/env python3
"""🧯️ How does an open reset end on a Mac with own unsent files? Real texts and times of g1-m08 (or another Mac), two scratch machines in the sandbox of base-trial.sh.

TRIAL=open-reset-trial.py zsh base-trial.sh <program the Macs run> <new scratch folder> --expect=today --rows=<tsv written/mtime_ms/bytes/sum/kind/secured/path> --texts=<folder of texts by sum> --marker=<ms> --store=<real store, read only> [--new=<new program>] [--limit=<files>]
a holds the fleet's versions, b is the Mac. b gets the version that was the head before its own edit, then its own texts with their real times and the marker; a gets today's versions. Then b starts, with the new program if given, until the marker is gone."""
import collections,csv,glob,os,sys
T=os.path.dirname(os.path.abspath(__file__));src=open(T+'/base-trial.py',encoding='utf8').read();cut=src.index("\ntry:\n start('a')");argv=sys.argv[:];sys.argv=[argv[0],argv[1],argv[2],'--expect=today','--cases=6'];exec(src[:cut]);O=dict(a[2:].split('=',1) for a in argv[3:] if a.startswith('--') and '=' in a)
MARK=int(O['marker']);real=O['store']+'/v1/';rd=lambda p:open(p,'rb').read();h=lambda b:hashlib.sha256(b).hexdigest();rows=[]
for r in csv.DictReader(open(O['rows'],encoding='utf8'),delimiter='\t'):
 f=O['texts']+'/'+r['sum']
 if os.path.isfile(f) and '/.git/' not in r['path']:rows.append((r['path'],rd(f),int(r['mtime_ms'])))
rows=rows[:int(O.get('limit','100000'))];want={p for p,_,_ in rows};J=collections.defaultdict(list)
for g in glob.glob(real+'origins/*/segments/*.jsonl'):
 for l in open(g,encoding='utf8',errors='replace'):
  i=l.find('"path":"')
  if i<0 or l[i+8:l.index('"',i+8)] not in want:continue
  x=json.loads(l);J[x['path']].append((x['hlc'],x.get('sha256')))
def blob_of(s):
 p=real+f'blobs/{s[:2]}/{s}' if s else ''
 return rd(p) if p and os.path.isfile(p) else None
base,head={},{}
for p,own,ms in rows:
 E=sorted(J[p]);before=[s for t,s in E if int(t.split('-')[0])<ms];base[p]=blob_of(before[-1]) if before else None;head[p]=blob_of(E[-1][1]) if E else None
print(f'files {len(rows)}, with an earlier version {sum(v is not None for v in base.values())}, with a version in the fleet today {sum(v is not None for v in head.values())}',flush=True)
def lay(t,p,data,ms=None):
 f=f'{S}/{t}/{p}';os.makedirs(os.path.dirname(f),exist_ok=True);open(f,'wb').write(data)
 if ms:os.utime(f,ns=(ms*1000000,ms*1000000))
def got(t,p):
 try:return rd(f'{S}/{t}/{p}')
 except OSError:return None
def install(program):
 data=rd(program);os.chmod(B,0o755);open(B,'wb').write(data);f=f'{root}/files/bin/repo-darwin-aarch64';os.chmod(f,0o755);open(f,'wb').write(data);d=json.load(open(f'{root}/sealed.json'));d['files'][0].update(bytes=len(data),sha256=h(data));d['createdMs']=int(time.time()*1000);json.dump(d,open(f'{root}/sealed.json','w'));print('program now',h(data)[:8],flush=True)
bad=1
try:
 start('a');start('b');time.sleep(5)
 B0={p:b for p,b in base.items() if b is not None}
 for p,b in B0.items():lay('a',p,b)
 need(lambda:all(got('b',p)==b for p,b in B0.items()),600,'b has the earlier versions');time.sleep(70);stop('b')
 for p,own,ms in rows:lay('b',p,own,ms)
 m=f'{S}/b/.cache/f/boot/rebaseline.json';os.makedirs(os.path.dirname(m),exist_ok=True);open(m,'w').write(json.dumps({'version':1,'sequence':0,'atMs':MARK,'by':'heal-trial'}))
 H0={p:b for p,b in head.items() if b is not None and b!=base[p]}
 stop('a')
 L0=os.path.expanduser('~/Documents/semio/');near=0
 for p,b in list(H0.items()):
  if not p.endswith(('.ts','.tsx','.mjs','.js','.rs')):continue
  text=b.decode('utf8','replace');d=os.path.dirname(p);names=[os.path.normpath(d+'/'+x) for x in re.findall(r'(?:from\s*|import\s*\(?\s*|#\[path\s*=\s*|include(?:_str|_bytes)?!\s*\(\s*)["\'](\.{0,2}[^"\'\n]*)["\']',text) if not x.startswith(('/','@','node:','bun:'))]
  for q in names:
   if q not in H0 and q not in want and os.path.isfile(L0+q) and not os.path.exists(f'{S}/a/{q}'):lay('a',q,rd(L0+q));near+=1
 print('neighbours laid on the sending machine from live:',near,flush=True)
 for p,b in H0.items():lay('a',p,b)
 start('a')
 def last_sent():
  out={}
  for g in sorted(glob.glob(f'{S}/store/v1/origins/scratch-a/segments/*.jsonl')):
   for l in open(g,encoding='utf8',errors='replace'):
    x=json.loads(l)
    if x['path'] in want and x['hlc']>=out.get(x['path'],('',))[0]:out[x['path']]=(x['hlc'],x.get('sha256'))
  return out
 count=-1;still=time.time()
 while time.time()-still<75:
  n=sum(v[1]==h(H0[p]) for p,v in last_sent().items() if p in H0)
  if n!=count:count,still=n,time.time()
  if n==len(H0):break
  time.sleep(3)
 L=last_sent();gone=[p for p in H0 if L.get(p,('',''))[1]!=h(H0[p])]
 for p in gone:head[p]=base[p] if p in L else None
 print(f'versions of today: {len(H0)}, really sent by a {len(H0)-len(gone)}, held back by its own checks {len(gone)} (these count with the earlier version)',flush=True)
 if 'new' in O:stop('a');install(O['new']);start('a')
 begun=time.time();start('b');ended=until(lambda:not os.path.exists(m),1500);print(f"the reset {'ended after %.0f s'%(time.time()-begun) if ended else 'DID NOT END within 1500 s'}",flush=True);time.sleep(90)
 c=collections.Counter();show=[]
 sent=collections.Counter()
 for g in glob.glob(f'{S}/store/v1/origins/scratch-b/segments/*.jsonl'):
  for l in open(g,encoding='utf8',errors='replace'):
   x=json.loads(l)
   if x['path'] in want:sent[x['path'],x.get('sha256')]+=1
 for p,own,ms in rows:
  now=got('b',p);kind='with a version in the fleet' if head[p] is not None else 'without one'
  mine=set(own.decode('utf8','replace').splitlines())-set((head[p] or b'').decode('utf8','replace').splitlines());left=len(mine&set((now or b'').decode('utf8','replace').splitlines()))
  what='REMOVED' if now is None else 'own text stays' if now==own else 'the fleet\'s text, same lines' if now==head[p] and not mine else 'REPLACED WHOLE' if now==head[p] else 'joined, all own lines' if left==len(mine) else f'OTHER, own lines lost'
  c[kind,what]+=1
  if what.isupper() or 'LOST' in what.upper() or 'REPLACED' in what:show.append((what,p[-80:]))
  if (p,h(own)) in sent:c['sent by itself','own old text']+=1
  elif any(q==p for q,_ in sent):c['sent by itself','joined text']+=1
 for k,v in sorted(c.items()):print('RESULT',*k,v,flush=True)
 for s in show[:8]:print('  ',*s)
 f=f'{S}/store/v1/origins/scratch-b/first-start.json';print('first-start list:',len(json.loads(json.load(open(f))['body'])['rows']) if os.path.exists(f) else 'none');bad=0
except RuntimeError as error:print('THE TRIAL STOPPED:',error)
finally:
 for p in procs.values():
  try:os.killpg(p.pid,signal.SIGKILL)
  except OSError:pass
  p.wait()
sys.exit(bad)

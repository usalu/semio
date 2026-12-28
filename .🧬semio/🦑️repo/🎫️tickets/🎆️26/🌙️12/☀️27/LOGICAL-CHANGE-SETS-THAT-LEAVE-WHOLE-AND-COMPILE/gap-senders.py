#!/usr/bin/env python3
"""📊️ Who sends importers whose new files stay behind: for every file a worker sent since a given hour today, the relative targets that live did not have when it was sent (still missing, or put by the hub later). `gap-senders.py [from hour, default 5]`"""
import glob,json,os,re,sys,time,collections
R='/Users/ueli/Documents/semio/';day=time.strftime('%Y-%m-%d');start=time.mktime(time.strptime(day+' %02d:00'%int((sys.argv+['5'])[1] if len(sys.argv)>1 else 5),'%Y-%m-%d %H:%M'))*1000
O='/Users/Shared/semio-store/v1/origins/';first,puts={},[]
for o in sorted(os.listdir(O)):
 for f in glob.glob(O+o+'/segments/*.jsonl'):
  if os.path.getmtime(f)*1000<start:continue
  for l in open(f,errors='replace'):
   try:e=json.loads(l)
   except ValueError:continue
   if e.get('operation')!='put':continue
   ms=int((e.get('hlc')or'0').split('-')[0]);p=e['path']
   if not e.get('base') and (p not in first or ms<first[p][0]):first[p]=(ms,o)
   if ms>=start and o.startswith('g1-m'):puts.append((ms,o,p,e.get('sha256','')))
REF=re.compile(r'''(?:\bfrom\s*|\bimport\s*\(\s*|\bimport\s+|new URL\(\s*|#\[path\s*=\s*|include_(?:str|bytes)!\(\s*)["']([^"'\n#$]+\.\w+)["']''')
rows,seen=[],set()
for ms,o,p,h in sorted(puts):
 if not p.endswith(('.ts','.tsx','.mjs','.rs')) or p.startswith('.🧬semio') :continue
 b=f'/Users/Shared/semio-store/v1/blobs/{h[:2]}/{h}'
 try:t=open(b,encoding='utf8',errors='replace').read()
 except OSError:continue
 for m in REF.finditer(t):
  r=m[1]
  if not (r.startswith('.') or p.endswith('.rs')) or r.startswith(('http','node:','@')):continue
  q=os.path.normpath(os.path.join(os.path.dirname(p),r))
  if q.startswith('..') or (q,o) in seen:continue
  live=os.path.exists(R+q);f=first.get(q)
  if live and not (f and f[1]=='g1-server' and f[0]>ms):continue
  if not live and re.search(r'/(pkg|dist|generated|target|node_modules)/|🤖️generated',q):continue
  seen.add((q,o));rows.append((o,ms,q,f[0] if live else None,p))
n=collections.defaultdict(lambda:[0,0,0,[]]);hour=collections.Counter()
for o,ms,q,done,p in rows:
 c=n[o];c[0]+=1;c[1]+='🧪️tests' in q or 'fixture' in q;c[2]+=done is None;hour[time.strftime('%H',time.localtime(ms/1000))]+=1
 if done:c[3].append((done-ms)/60000)
print('gaps',len(rows),'by hour',dict(sorted(hour.items())));print('sender\tgaps\tof these tests/data\tstill missing\tminutes until restored (median)')
for o,c in sorted(n.items(),key=lambda x:-x[1][0]):print(o,c[0],c[1],c[2],round(sorted(c[3])[len(c[3])//2]) if c[3] else '-',sep='\t')

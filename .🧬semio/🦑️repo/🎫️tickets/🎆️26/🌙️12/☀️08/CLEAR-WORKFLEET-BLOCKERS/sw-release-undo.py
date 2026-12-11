import json,os,hashlib,sys,glob,shutil,time
mode=sys.argv[1] if len(sys.argv)>1 else 'dry'
S='/Users/Shared/semio-store/v1'
rel={}
for l in open('.cache/f/release.jsonl'):
  r=json.loads(l)
  if r['outcome']=='released':rel[r['hlc']]=r
paths={r['path'] for r in rel.values()}
ev={}
for seg in glob.glob(S+'/origins/*/segments/*.jsonl'):
  for l in open(seg,encoding='utf8',errors='ignore'):
    try:e=json.loads(l)
    except:continue
    if e.get('path') in paths:
      e['origin_of']=e['hlc'].split('-',2)[2]
      ev.setdefault(e['path'],[]).append(e)
sha=lambda p:hashlib.sha256(open(p,'rb').read()).hexdigest() if os.path.isfile(p) else None
out={'restore':[],'moved':[],'nolost':[],'ok':0}
for h,r in rel.items():
  lst=sorted(ev.get(r['path'],[]),key=lambda e:e['hlc']);ix=[i for i,e in enumerate(lst) if e['hlc']==h]
  if not ix:continue
  i=ix[0]
  while i>0 and lst[i-1]['origin_of']==r['origin'] and lst[i-1].get('sha256')==r['sha256']:i-=1
  ring=[e['sha256'] for e in lst[:i] if e.get('sha256')];head=lst[i-1].get('sha256') if i>0 and lst[i-1]['operation']=='put' else None
  s=r['sha256']
  if head is None:out['ok']+=1;continue
  hold=True if False else s==head or (s in ring and (ring.index(s)<(ring.index(head) if head in ring else len(ring))))
  if not hold:out['ok']+=1;continue
  lost=os.path.join('.cache/f/lost',h,r['path'])
  if not os.path.exists(lost):out['nolost'].append(r['path']);continue
  if sha(r['path'])!=s:out['moved'].append(r['path']);continue
  ls=sha(lost)
  if ls==s or not any(e.get('sha256')==ls and e['hlc']>h for e in lst):out['ok']+=1;continue
  out['restore'].append((r['origin'],h,r['path'],lost))
print({k:(len(v) if isinstance(v,list) else v) for k,v in out.items()})
for x in out['restore'][:40]:print('restore',x[0],x[2][-95:])
for p in out['moved'][:10]:print('moved',p[-95:])
if mode=='apply':
  for o,h,p,lost in out['restore']:
    cur=sha(p)
    if cur!=rel[h]['sha256']:continue
    tmp=p+'.sw-undo';shutil.copy2(lost,tmp);os.replace(tmp,p)
    open('.cache/f/release-undo.jsonl','a').write(json.dumps({'version':1,'wallMs':int(time.time()*1000),'origin':o,'hlc':h,'path':p,'restored':sha(p)})+'\n')

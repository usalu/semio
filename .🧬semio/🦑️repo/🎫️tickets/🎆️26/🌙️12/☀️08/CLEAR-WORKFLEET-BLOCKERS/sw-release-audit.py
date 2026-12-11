import json,os,hashlib,glob,sys
S='/Users/Shared/semio-store/v1'
rel={}
for l in open('.cache/f/release.jsonl'):
  r=json.loads(l)
  if r['outcome']=='released':rel[r['hlc']]=r
undone={json.loads(l)['hlc'] for l in open('.cache/f/release-undo.jsonl')} if os.path.exists('.cache/f/release-undo.jsonl') else set()
paths={r['path'] for r in rel.values()}
ev={}
for seg in glob.glob(S+'/origins/*/segments/*.jsonl'):
  for l in open(seg,encoding='utf8',errors='ignore'):
    try:e=json.loads(l)
    except:continue
    if e.get('path') in paths:ev.setdefault(e['path'],[]).append(e)
sha=lambda p:hashlib.sha256(open(p,'rb').read()).hexdigest() if os.path.isfile(p) else None
cls={'no-lost':0,'lost-not-newer':0,'restored-by-undo':0,'overwrote-newer-healed':[],'overwrote-newer-open':[],'overwrote-newer-restorable':[]}
for h,r in rel.items():
  lost=os.path.join('.cache/f/lost',h,r['path'])
  if not os.path.exists(lost):cls['no-lost']+=1;continue
  lst=sorted(ev.get(r['path'],[]),key=lambda e:e['hlc']);ls=sha(lost)
  newer=ls!=r['sha256'] and any(e.get('sha256')==ls and e['hlc']>h for e in lst)
  if not newer:cls['lost-not-newer']+=1;continue
  if h in undone:cls['restored-by-undo']+=1;continue
  cur=sha(r['path']);latest=[e for e in lst if e.get('sha256')][-1]['sha256'] if lst else None
  if cur==r['sha256']:cls['overwrote-newer-restorable'].append((r['origin'],r['path']))
  elif cur==ls or cur==latest:cls['overwrote-newer-healed'].append((r['origin'],r['path']))
  else:cls['overwrote-newer-open'].append((r['origin'],r['path'],cur and cur[:8],ls[:8],latest and latest[:8]))
print({k:(len(v) if isinstance(v,list) else v) for k,v in cls.items()})
for x in cls['overwrote-newer-open']:print('open',x)

if len(sys.argv)>1 and sys.argv[1]=='apply':
  import shutil,time
  n=0
  for h,r in rel.items():
    if (r['origin'],r['path']) not in set(cls['overwrote-newer-restorable']):continue
    lost=os.path.join('.cache/f/lost',h,r['path'])
    if sha(r['path'])!=r['sha256'] or not os.path.exists(lost):continue
    tmp=r['path']+'.sw-undo';shutil.copy2(lost,tmp);os.replace(tmp,r['path']);n+=1
    open('.cache/f/release-undo.jsonl','a').write(json.dumps({'version':1,'wallMs':int(time.time()*1000),'origin':r['origin'],'hlc':h,'path':r['path'],'restored':sha(r['path'])})+'\n')
  print('restored',n)

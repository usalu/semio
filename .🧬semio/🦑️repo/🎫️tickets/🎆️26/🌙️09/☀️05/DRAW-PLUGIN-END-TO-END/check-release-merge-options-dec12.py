"""🧩 Compare the staged release against exact local and coordinator source cuts."""

import collections,hashlib,json,pathlib,subprocess,sys,tempfile,zipfile
stage,proof,output=map(pathlib.Path,sys.argv[1:])
def sha(b): return hashlib.sha256(b).hexdigest() if b is not None else None
def tail(p):
 return p.split('✳️any/')[-1].split('🔨️modules/')[-1]
with zipfile.ZipFile(stage) as cand, zipfile.ZipFile(proof) as proof:
 m=json.loads(proof.read('manifest.json')); s=json.loads(cand.read('stage.json')); counts=collections.Counter(); detail=[]
 latest=dict(m['entries'])
 for e in sorted(m['matches'],key=lambda x:x['hlc']): latest[e['path']]=e
 out=output.parent
 with tempfile.TemporaryDirectory(dir=out) as d, zipfile.ZipFile(output,'x',zipfile.ZIP_DEFLATED) as a:
  inputs=[pathlib.Path(d)/k for k in ('candidate','base','live','peer')]
  for i,(p,b) in enumerate(sorted(s['bases'].items())):
   l=m['live'][p]; c=cand.read('tree/'+p); h=sha(c)
   peer=latest.get(p); r=peer['sha256'] if peer and peer['operation']=='put' else None
   row={'path':p,'base':b,'live':l,'coordinator':r,'candidate':h}
   for k,v in [('live',l),('coordinator',r)]:
    status='unknown'
    if v==h: status='result_already_current'
    elif v==b: status='recorded_base_matches'
    elif h==b: status='preserve_source_change'
    elif v is None or b is None: status='requires_explicit_resolution'
    else:
     base=pathlib.Path('/Volumes/semio-store/v1/blobs')/b[:2]/b
     if l==b:
      exact_base=proof.read(f'live/{i}')
     elif r==b:
      exact_base=proof.read(f'peer/{b}')
     else:
      exact_base=base.read_bytes() if base.is_file() else None
     if exact_base is None:
      status='recorded_base_missing'
     else:
      base=exact_base; side=proof.read(f'live/{i}' if k=='live' else f'peer/{v}')
      assert sha(side)==v and sha(base)==b
      for f,bytes_ in zip(inputs,[c,base,side]): f.write_bytes(bytes_)
      merged=subprocess.run(['/usr/bin/diff3','-m',*map(str,inputs[:3])],capture_output=True,check=False)
      if merged.returncode not in (0,1): raise RuntimeError(merged.stderr)
      if merged.returncode==0:
       reverse=subprocess.run(['/usr/bin/diff3','-m',str(inputs[2]),str(inputs[1]),str(inputs[0])],capture_output=True,check=False)
       assert reverse.returncode==0 and reverse.stdout==merged.stdout,(p,k)
       status='automatic_candidate'
       row[k+'Merge']=sha(merged.stdout)
       a.writestr(f'{k}/{i}',merged.stdout)
      else:
       status='overlapping_edits'
    row[k+'Status']=status
    counts[f'{k}:{status}']+=1
   detail.append(row)
  result={'stageSha256':sha(stage.read_bytes()),'proofSha256':sha(pathlib.Path(sys.argv[2]).read_bytes()),'snapshot':m['snapshot'],'events':m['eventCount'],'heads':m['heads'],'counts':dict(counts),'paths':detail}
  a.writestr('manifest.json',json.dumps(result,ensure_ascii=False))
 print(json.dumps(counts,indent=2))
 for row in detail:
  l,r=row['liveStatus'],row['coordinatorStatus']
  if (l,r)!=('recorded_base_matches','recorded_base_matches'):
   print(l,r,tail(row['path']))

"""🧭 Record exact browser candidate inputs without materializing a source cut."""
from pathlib import Path
import hashlib,json,zipfile
p=Path(__file__).parent;g=p/'🗑️generated'
def sha(data):return hashlib.sha256(data).hexdigest()
expected={'draw-editor-mounted-peer-dec13.zip':'b1ab0ea3d130de2ca0bc57abc6380e2238f6c933ec47309e8ac548564260dba4','draw-viewer-paired-consumer-dec12.zip':'f668a49dd6f0121a8927fb5214d80ba58b7cb922fc9409abdffc61cd531583af','canvas-borrowed-lanes-r2-dec12.zip':'af8a48620538622a8159898f688a075dbcaa503971dd8963a43cebd93c2dbbb1','canvas-ui-scene-peer-dec12.zip':'43b3816302c1915985b3a2ef53a3538c20f3d15fc62e237b2787b643aea4eb69','draw-mounted-editor-metadata-overlay-dec12.zip':'68dd4db220ca927b2b91891b57d8ca548d1e612d6264851d5c78e97ac1d12f95','draw-retained-host-abi-dec12.zip':'abc3a4d03fcb5f1c29e535538fe63b7e1bf28284adbd66217f9b625cc9374d23','draw-selection-mutation-descriptor-dec12.zip':'5a08fe20fef2d32ab9829bc472a2985d2d7320880aa59fcc2fad3166641e3d07'}
archives={}
for name,digest in expected.items():
 assert sha((g/name).read_bytes())==digest,name
 archives[name]=zipfile.ZipFile(g/name)
previous=g/'draw-mounted-fully-reconciled-dec13.zip'
assert sha(previous.read_bytes())=='bdaafb07b9260b46e18e7eb161432929a4fcfb9973b5e51424ff5e5f3cd13ce3'
with zipfile.ZipFile(previous) as old:
 oldstage=json.loads(old.read('stage.json'));new=archives['draw-editor-mounted-peer-dec13.zip'];newstage=json.loads(new.read('stage.json'))
 assert set(oldstage['bases'])<set(newstage['bases']) and len(set(newstage['bases'])-set(oldstage['bases']))==2
 assert all(oldstage['bases'][k]==newstage['bases'][k] for k in oldstage['bases'])
 changes=[k for k in oldstage['bases'] if old.read('tree/'+k)!=new.read('tree/'+k)]
 assert len(changes)==1 and changes[0].endswith('🧵️mounted/🦀️.rs')
 assert sha(old.read('tree/'+changes[0]))=='ac0cc5dba11ea378b9e4f9930e057c146dac44e086b62a92225a1d32c16d78ca'
 assert sha(new.read('tree/'+changes[0]))=='e345728c82621df7c7ba0ab26d6127bd56b309a64df09e0074ae353d87143d55'
selected={}
for name in list(expected)[:3]:
 z=archives[name]; stage=json.loads(z.read('stage.json')); assert not stage['deletes']
 bodies={n.removeprefix('tree/') for n in z.namelist() if n.startswith('tree/') and not n.endswith('/')};assert bodies==set(stage['bases'])
 for path in sorted(bodies):
  assert path not in selected,path
  body=z.read('tree/'+path); selected[path]={'archive':name,'member':'tree/'+path,'sha256':sha(body),'bytes':len(body),'base':stage['bases'][path]}
assert len(selected)==34
z=archives['canvas-ui-scene-peer-dec12.zip']; evidence=json.loads(z.read('manifest.json'));heads=dict(evidence['entries'])
for event in sorted(evidence['matches'],key=lambda x:x['hlc']):heads[event['path']]=event
peer=[]
for path,local in evidence['live'].items():
 h=heads.get(path);digest=h.get('sha256') if h and h.get('operation')=='put' else None
 if digest and digest!=local:
  assert path not in selected;body=z.read('peer/'+digest);assert sha(body)==digest
  peer.append({'path':path,'archive':'canvas-ui-scene-peer-dec12.zip','member':'peer/'+digest,'sha256':digest,'captured_local_sha256':local,'bytes':len(body)})
assert len(peer)==3
editor='draw-mounted-editor-metadata-overlay-dec12.zip';z=archives[editor];manifest=json.loads(z.read('manifest.json'));unresolved=[]
for path,row in sorted(manifest['files'].items()):
 body=z.read('tree/'+path);digest=sha(body);assert digest==row['sha256'];other=selected.get(path)
 unresolved.append({'path':path,'archive':editor,'member':'tree/'+path,'sha256':digest,'bytes':len(body),'sources':row['sources'],'overlap':None if other is None else ('identical' if other['sha256']==digest else 'different')})
assert len(unresolved)==198
supplement=[]
for name in ('draw-retained-host-abi-dec12.zip','draw-selection-mutation-descriptor-dec12.zip'):
 z=archives[name];meta=json.loads(z.read('stage.json'));assert not meta['deletes']
 for path,base in sorted(meta['bases'].items()):
  body=z.read('tree/'+path);supplement.append({'path':path,'archive':name,'member':'tree/'+path,'sha256':sha(body),'bytes':len(body),'base':base})
assert len(supplement)==7
result={'version':1,'kind':'diagnostic-source-selection-not-owned-cut','predecessor':{'archive':previous.name,'sha256':sha(previous.read_bytes()),'changed_mounted_root':changes[0]},'inputs':expected,'selected_stages':[dict(path=k,**v) for k,v in sorted(selected.items())],'captured_peer_prerequisites':sorted(peer,key=lambda x:x['path']),'unresolved_editor_diagnostic':unresolved,'unresolved_editor_guarded_supplements':supplement,'limitations':['Editor diagnostic overlay carries unresolved base guards and is not selected; two peer-based Editor callers are selected.','Captured peer prerequisites are not a current full checkout cut.','The mounted stage and independent Viewer/R2 stages have not all been built in one source-coherent graph.','This manifest is not a repo stage, an owned snapshot, a build receipt or authority to publish.']}
out=g/'draw-browser-editor-source-selection-dec13.json';out.write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n');print('selected',len(selected),'peer',len(peer),'editor',len(unresolved),'supplements',len(supplement),'sha256',sha(out.read_bytes()));print('editor overlaps',{x:sum(1 for row in unresolved if row['overlap']==x) for x in (None,'identical','different')})

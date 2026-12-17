import tarfile, pathlib, hashlib, json, difflib
T=pathlib.Path(__file__).parent
G=T/'🗑️generated'; root=G/'paste-array-route'; old=G/'paste-array-ownership'; src=G/'paste-leaf'; archive=G/'packet-coverage-route-stage.tar.gz'
names=['array_assembler.rs','array_item_stream.rs','packet_consumer.rs','cell_depot.rs','coordinator.rs','🦀️.rs']
with tarfile.open(archive,'r:gz') as tar:
 for name in names:
  hits=[m for m in tar.getmembers() if '/📋️packet/' in m.name and m.name.endswith('/'+name) and '/🧪️tests/' not in m.name]
  if len(hits)!=1:raise RuntimeError((name,len(hits)))
  (root/('base-'+name)).write_bytes(tar.extractfile(hits[0]).read())

def compose(base,oldbase,candidate):
 orig=oldbase.splitlines(keepends=True); new=candidate.splitlines(keepends=True); current=base.splitlines(keepends=True)
 edits=[(a,b,new[c:d]) for tag,a,b,c,d in difflib.SequenceMatcher(a=orig,b=new,autojunk=False).get_opcodes() if tag!='equal']
 offset=0
 for a,b,replacement in edits:
  start=max(0,a-3);end=min(len(orig),b+3);pattern=orig[start:end]
  matches=[i for i in range(len(current)-len(pattern)+1) if current[i:i+len(pattern)]==pattern]
  if len(matches)!=1:raise RuntimeError('ambiguous or missing context at old lines '+str((a,b,len(matches))))
  i=matches[0]+a-start;current[i:i+b-a]=replacement
 return ''.join(current)
for name in ['array_assembler.rs','array_item_stream.rs','packet_consumer.rs','cell_depot.rs','coordinator.rs']:
 oldname=(G/'paste-coordinator/coordinator.rs') if name=='coordinator.rs' else src/name
 try:(root/name).write_text(compose((root/('base-'+name)).read_text(),oldname.read_text(),(old/name).read_text()))
 except Exception as e:print(name,':',e)
print('done')

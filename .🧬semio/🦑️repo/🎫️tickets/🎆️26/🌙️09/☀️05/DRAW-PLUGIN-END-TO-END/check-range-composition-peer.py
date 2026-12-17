"""🔎 Read one coordinator snapshot path without changing the store."""
import json, sys
from pathlib import Path
root=Path(sys.argv[1]); snapshot=Path(sys.argv[2]); output=Path(sys.argv[3]); scope=json.loads(Path(sys.argv[4]).read_text())
module=(root/'compare-current-coordinator-dec12.py').read_text(); ns={}; exec(module[:module.index('import zipfile')],ns)
before=snapshot.stat();hlc,count,cursors,entries=ns['snapshot_entries'](snapshot,set(scope));after=snapshot.stat()
assert (before.st_ino,before.st_size,before.st_mtime_ns)==(after.st_ino,after.st_size,after.st_mtime_ns)
result={'snapshotHlc':hlc,'count':count,'checkpoints':cursors,'items':[{'path':p,'snapshot':entries.get(p)} for p in scope],'heldScope':{'items':[]}}
with output.open('x') as out: json.dump(result,out,ensure_ascii=False,indent=2)
print(json.dumps({'snapshot':hlc,'entries':count,'paths':len(scope),'found':len(entries)}))

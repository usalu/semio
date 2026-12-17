import json,itertools,re
from pathlib import Path
f=Path('C:/Users/Ueli/.codex/sessions/2026/12/17/rollout-2026-12-17T01-47-36-01a28178-045b-7e43-9c5a-5361b7e396ce.jsonl')
with f.open(encoding='utf-8') as stream: obj=json.loads(next(itertools.islice(stream,792,None)))
s=obj['payload']['input']; outer=json.loads('"'+s.split('code:"',1)[1].split('",title:',1)[0]+'"')
common=re.search(r'var common=`(.*?)`;',outer,re.S).group(1)
b=Path('✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/📈️analysis/🧬️schema/🧬️mutations')
for var,folder in [('cr','🧩️create-mesh-size'),('de','🗑️delete-mesh-size')]:
 data=re.search(r'var '+var+r'=`(.*?)`;',outer,re.S).group(1).replace('${common}',common)
 p=b/folder/'🦀️.rs'; p.parent.mkdir(parents=True,exist_ok=True)
 if not p.exists(): p.write_text(data,encoding='utf-8'); print('restored',p)

import json,itertools,re
from pathlib import Path
f=Path('C:/Users/Ueli/.codex/sessions/2026/12/17/rollout-2026-12-17T01-47-36-01a28178-045b-7e43-9c5a-5361b7e396ce.jsonl')
with f.open(encoding='utf-8') as stream: lines=list(stream)
b=Path('✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/📈️analysis/🧬️schema/🧬️mutations')
for row,var,folder in [(383,'code','🩹️change-mesh-size'),(1089,'cm','🩹️change-analysis-settings')]:
 s=json.loads(lines[row-1])['payload']['input']; outer=json.loads('"'+s.split('code:"',1)[1].split('",title:',1)[0]+'"'); data=re.search(r'var '+var+r'=`(.*?)`;',outer,re.S).group(1); p=b/folder/'🦀️.rs'; p.parent.mkdir(parents=True,exist_ok=True)
 if not p.exists(): p.write_text(data,encoding='utf-8'); print('restored',folder)
s=json.loads(lines[1237])['payload']['input']; outer=json.loads('"'+s.split('code:"',1)[1].split('",title:',1)[0]+'"'); prefix=outer.split(";var folder=sub+",1)[0]; dest=b/'🩹️change-mesh-settings/🦀️.rs'
if not dest.exists():
 import subprocess
 js=prefix+';process.stdout.write(code);'; result=subprocess.run(['node','-e',js],capture_output=True,check=True); dest.parent.mkdir(parents=True,exist_ok=True); dest.write_bytes(result.stdout); print('restored mesh settings')

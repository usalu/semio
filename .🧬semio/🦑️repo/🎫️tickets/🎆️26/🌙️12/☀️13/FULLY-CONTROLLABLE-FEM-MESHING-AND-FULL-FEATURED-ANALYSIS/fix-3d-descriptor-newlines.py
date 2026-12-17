from pathlib import Path
import json
b=Path('✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/📈️analysis/🧬️schema/🧬️mutations')
for d in ['🧩️create-mesh-size','🗑️delete-mesh-size','🩹️change-mesh-size','🩹️change-mesh-settings','🩹️change-analysis-settings']:
 p=b/d/'🔣️.json'; s=p.read_text(encoding='utf-8')
 if s.endswith('\\n'): p.write_text(s[:-2]+'\n',encoding='utf-8')
 for q in (p,b/d/'🧬️schema/🔣️.json',b/d/'🧪️tests/🔣️mutation.json'): json.loads(q.read_text(encoding='utf-8'))
 print('parsed',d)

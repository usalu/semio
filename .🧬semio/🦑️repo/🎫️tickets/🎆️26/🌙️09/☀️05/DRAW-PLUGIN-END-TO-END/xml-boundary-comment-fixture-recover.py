import json
from pathlib import Path
p=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🧪️tests/🧫️fixtures/cursor-comment.json')
data={'cases':[{'placement':'prolog','body':'x','repeat':4096,'budget':7,'valid':True},{'placement':'epilog','body':'界','repeat':2048,'budget':7,'valid':True},{'placement':'prolog','body':'x','repeat':4096,'budget':7,'valid':False}]}
for row in data['cases']: row.update(cancelAfter=10,workSlack=3)
if p.exists() and json.loads(p.read_text())!=data: raise RuntimeError('existing fixture differs')
p.parent.mkdir(parents=True,exist_ok=True)
p.write_text(json.dumps(data,ensure_ascii=False,indent=2)+'\n')

import importlib.util
import json
from pathlib import Path

root = Path(__file__).resolve().parents[7]
norm = root / '✏️s/🔌️plugins/📕️norm'
spec = importlib.util.spec_from_file_location('trace_codegen', norm / '⚖️compliance/🧭️spec-trace/🧰️codegen/🐍️.py')
codegen = importlib.util.module_from_spec(spec)
spec.loader.exec_module(codegen)
folder = Path(codegen.trace_dir('din18599'))
path = folder / '🔣️.json'
doc = json.loads(path.read_text(encoding='utf-8'))
item = {'id':'DE-24-SFP','clause':'dena guide 2023 §8.7 equation 1','entity':'VentilationSystem','realisation':{'kind':'check','checks':['din18599.3.specific-fan-power']},'description':{'en':'Reports specific fan power from the recorded electrical power and airflow; the applicable project limit is not assumed.','de':'Zeigt die spezifische Ventilatorleistung aus elektrischer Leistung und Luftvolumenstrom; eine geltende Projektgrenze wird nicht vorausgesetzt.'}}
if item['id'] not in doc['specIds']:
    doc['specIds'].append(item['id'])
    doc['items'].append(item)
    next(section for section in doc['sections'] if section['id']=='building-systems')['specIds'].append(item['id'])
rust = codegen.render_rust(doc)
path.write_text(json.dumps(doc,ensure_ascii=False,indent=1)+'\n',encoding='utf-8')
(folder / '🦀️.rs').write_text(rust,encoding='utf-8')
print('din18599',len(doc['items']),'trace rows')

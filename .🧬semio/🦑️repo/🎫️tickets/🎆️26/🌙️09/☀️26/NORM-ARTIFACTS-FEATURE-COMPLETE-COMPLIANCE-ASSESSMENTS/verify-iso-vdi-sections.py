import importlib.util
import json
from collections import Counter
from pathlib import Path

root = Path(__file__).resolve().parents[7]
norm = root / '✏️s/🔌️plugins/📕️norm'
generator = norm / '⚖️compliance/🧭️spec-trace/🧰️codegen/🐍️.py'
spec = importlib.util.spec_from_file_location('trace_codegen', generator)
codegen = importlib.util.module_from_spec(spec)
spec.loader.exec_module(codegen)
expected = {
    'iso16757': {'ISO-05': 'geometry', 'ISO-11': 'geometry', 'ISO-10': 'exchange', 'ISO-12': 'exchange'},
    'vdi3805': {'VD-65-DRAFT': 'electrical', 'VD-22-SCOPE': 'building-services', 'VD-22-71015': 'heat-pump-records', 'VD-23-71003': 'ventilation-records', 'VD-29-71022': 'pipes'},
}
for code, anchors in expected.items():
    folder = Path(codegen.trace_dir(code))
    doc = json.loads((folder / '🔣️.json').read_text(encoding='utf-8'))
    owners = [(spec_id, section['id']) for section in doc['sections'] for spec_id in section['specIds']]
    assert Counter(spec_id for spec_id, _ in owners) == Counter(item['id'] for item in doc['items'])
    assert all(dict(owners)[spec_id] == group for spec_id, group in anchors.items())
    assert all('part' not in section and section['title']['en'] != section['title']['de'] for section in doc['sections'])
    assert (folder / '🦀️.rs').read_text(encoding='utf-8') == codegen.render_rust(doc)
    print(code, len(owners), 'rows verified')

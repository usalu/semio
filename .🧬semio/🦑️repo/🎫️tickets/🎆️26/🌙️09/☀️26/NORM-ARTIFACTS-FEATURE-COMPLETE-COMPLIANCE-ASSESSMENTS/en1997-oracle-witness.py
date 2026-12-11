from pathlib import Path
import importlib.util
import json
import sys
import types

root = Path.cwd()
base = root / '✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌍️en1997/🏅️standards/🔖️1/🪆️subsets/✳️any'
fixture = base / '🧪️tests/🧫️fixtures/🧬️mutations/🏛️change-load-case-precautions/✅apply'
schema = json.loads((base / '🧬️schema/📸️snapshot/🔣️.json').read_text())
taxonomy = json.loads((root / '✏️s/🔌️plugins/📕️norm/🧪️tests/🧫️fixtures/📇️mutation-leaf-taxonomy-v1/🔣️.json').read_text())
host = types.ModuleType('semio_repo_test')
host.Adapter = type('Adapter', (), {})
host.Outcome = type('Outcome', (), {'__init__': lambda self, projection, raw=None: setattr(self, 'projection', projection)})
host.digest = lambda value: value
sys.modules['semio_repo_test'] = host
path = root / '✏️s/🔌️plugins/📕️norm/🔮️oracles/🏃️execution/🐍️.py'
spec = importlib.util.spec_from_file_location('en1997_independent_oracle', path)
engine = importlib.util.module_from_spec(spec)
spec.loader.exec_module(engine)
rows = [row for row in taxonomy['rows'] if row.get('artifact') == '🌍️en1997']
engine.declare_kinds(rows)
read = lambda name: json.loads((fixture / ('🔣️.' + name + '.json')).read_text())
before = engine.canonical_snapshot(read('before'), schema)
after = engine.canonical_snapshot(read('after'), schema)
wire = read('mutation')
arguments = {k:v for k,v in wire.items() if k != 'mutation'}
kind = 'change-load-case-precautions'
raw = json.loads(json.dumps(before))
for footing in raw['footings']:
    for case in footing['loadCases']:
        for key in ('precautionReference', 'precautionAssessment', 'precautionConclusion'):
            case.pop(key, None)
assert engine.canonical_snapshot(raw, schema) == before
assert engine.canonical_snapshot(before, schema) == before
mutated = engine.canonical_snapshot(engine.apply_mutation(before, kind, arguments), schema)
assert mutated == after
steps = engine.inverse_mutation([kind], before, kind, arguments)
assert len(steps) == 1
restored = mutated
for inverse_kind, payload in steps:
    restored = engine.canonical_snapshot(engine.apply_mutation(restored, inverse_kind, payload), schema)
assert restored == before
clear = {**arguments, 'reference': None, 'conclusion': 'inadequate'}
cleared = engine.canonical_snapshot(engine.apply_mutation(mutated, kind, clear), schema)
target = next(c for f in cleared['footings'] if f['id'] == 'footing-F1' for c in f['loadCases'] if c['id'] == 'lc-bsP')
assert target['precautionReference'] is None
assert target['precautionAssessment'] == 'Independent review'
assert target['precautionConclusion'] == 'inadequate'
assert all(c['precautionReference'] is None for f in cleared['footings'] for c in f['loadCases'] if (f['id'], c['id']) != ('footing-F1', 'lc-bsP'))
class Context:
    def input_bytes(self, uri):
        relative = uri.removeprefix("shared://🧬️mutations/")
        return (base / "🧪️tests/🧫️fixtures/🧬️mutations" / relative).read_bytes()

subset = engine.Subset("EN 1997", [kind], {kind:("🏛️change-load-case-precautions", "✅apply")}, "unused", "norm.en1997.dsl", snapshot_schema=schema)
context = Context()
assert engine.mutate_handler(subset, kind)(context).projection == after
assert engine.inverse_handler(subset, kind)(context).projection == {"mutated": after, "restored": before}
old_kind = "change-load-case-moment-variable"
old_subset = engine.Subset("EN 1997", [old_kind], {old_kind:("🏛️change-load-case-moment-variable", "✅apply")}, "unused", "norm.en1997.dsl", snapshot_schema=schema)
old = engine.mutate_handler(old_subset, old_kind)(context).projection
assert all(c.get("precautionReference", "missing") is None for f in old["footings"] for c in f["loadCases"])
assert engine.inverse_handler(old_subset, old_kind)(context).projection["restored"] == engine.canonical_snapshot(json.loads((base / "🧪️tests/🧫️fixtures/🧬️mutations/🏛️change-load-case-moment-variable/✅apply/🔣️.before.json").read_text()), schema)
print('Independent Python oracle: handlers, schema null normalization, three-field apply, inverse, clear and case isolation passed')

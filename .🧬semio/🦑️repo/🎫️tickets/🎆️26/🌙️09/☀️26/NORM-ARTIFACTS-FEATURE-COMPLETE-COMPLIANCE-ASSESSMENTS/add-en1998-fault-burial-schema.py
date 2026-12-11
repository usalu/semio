"""🛤️ Verify the EN 1998 fault-burial schema and generated trace."""
import importlib.util, json
from pathlib import Path
root=Path.cwd()
base=root/'✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any'
inputs=json.loads((base/'🧬️schema/📐️formulas/📇️catalogue/📚️inputs/🔣️.json').read_text())['inputs']
assert {row['key'] for row in inputs if row['scope']=='C98-29'} == {'pipe_burial_basis','pipe_burial_selected','pipe_burial_practical','pipe_burial_friction'}
trace=base/'🧭️spec-trace/🔣️.json'; doc=json.loads(trace.read_text()); generator=root/'✏️s/🔌️plugins/📕️norm/⚖️compliance/🧭️spec-trace/🧰️codegen/🐍️.py'
spec=importlib.util.spec_from_file_location('tracegen',generator); mod=importlib.util.module_from_spec(spec); spec.loader.exec_module(mod)
assert (trace.parent/'🦀️.rs').read_text()==mod.render_rust(doc)
assert next(x for x in doc['items'] if x['id']=='ST-11')['realisation']['entry']=='C98-29'
print('EN 1998 fault burial schema and canonical trace verified')

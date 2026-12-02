"""🧪 Export the real-deck oracle results for an independent geometry check."""
import importlib.util
import json
from pathlib import Path
import sys

sys.dont_write_bytecode = True
here = Path(__file__).parent
spec = importlib.util.spec_from_file_location('regression', here / 'animate-oracle-regression.py')
regression = importlib.util.module_from_spec(spec)
spec.loader.exec_module(regression)
feature = (regression.subset / '🧪️tests/🧭️mutate-presentation-1/🥒️.feature').read_text()
rows = [line.strip().strip('|').split('|') for line in feature.splitlines() if line.strip().startswith('|')]
examples = [(kind.strip(), json.loads(params.strip())) for kind, params in rows if kind.strip() != 'id'][:8]
base = regression.oracle._read_base(regression.Context())
results = [{'kind': kind, 'params': params, 'after': regression.oracle._mutate_for(kind)(regression.Context(params)).projection, 'restored': regression.oracle._inverse_for(kind)(regression.Context(params)).projection} for kind, params in examples]
ordered = [examples[i] for i in (0, 1, 2, 5, 6, 7, 4, 3)]
scene = base
steps = []
for kind, params in ordered:
    before = scene
    scene = regression.oracle.APPLIERS[kind](before, params)
    steps.append({'kind': kind, 'params': params, 'before': before, 'after': scene})
for step in reversed(steps):
    scene = regression.oracle.inverse_apply(step['kind'], step['before'], step['params'], scene)
assert scene == base
out = here / '🗑️generated'
out.mkdir(exist_ok=True)
(out / 'animate-oracle.json').write_text(json.dumps({'base': base, 'results': results, 'sequence': steps}))

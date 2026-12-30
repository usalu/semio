"""🔎️ Lists the documents below the given folders that hold a number outside the bounds of the EN 1991 snapshot schema, and the edit mutations whose value has no bound although its field has one. Usage: python3 en1991-bounds-check.py <subset root with the schema> <folder>..."""
import json, pathlib, re, sys

D = pathlib.Path(sys.argv[1])
snap = json.loads((D / '🧬️schema/📸️snapshot/🔣️.json').read_text())
owners = [('', snap)] + list(snap['$defs'].items())
bound = {(o, f): k for o, b in owners for f, s in (b.get('properties') or {}).items() if s.get('type') == 'number' for k in ('exclusiveMinimum', 'minimum') if k in s}
refs = {(o, f): (s.get('items') or {}).get('$ref', '').split('/')[-1] for o, b in owners for f, s in (b.get('properties') or {}).items()}
out = {}


def visit(o, own, tag):
    for k, v in o.items():
        b = bound.get((own, k))
        if b and isinstance(v, (int, float)) and (v < 0 or (v == 0 and b == 'exclusiveMinimum')):
            out.setdefault(tag, set()).add(f'{own}.{k}={v}')
        if refs.get((own, k)) and isinstance(v, list):
            for x in v:
                if isinstance(x, dict):
                    visit(x, refs[(own, k)], tag)


def walk(o, tag):
    if isinstance(o, dict):
        if 'snowZone' in o and 'windFaces' in o:
            return visit(o, '', tag)
        for v in o.values():
            walk(v, tag)
    elif isinstance(o, list):
        for v in o:
            walk(v, tag)


for folder in sys.argv[2:]:
    for p in pathlib.Path(folder).rglob('*.json'):
        try:
            walk(json.loads(p.read_text()), str(p.relative_to(folder)))
        except ValueError:
            continue
print('bounds', len(bound), 'documents outside', len(out))
for k, v in sorted(out.items()):
    print(' ', k, sorted(v))
free = [p.parent.parent.name for p in (D / '🧬️schema/🧬️mutations').glob('*/🧬️schema/🔣️.json') for s in json.loads(p.read_text()).get('properties', {}).values() if s.get('type') == 'number' and not {'minimum', 'exclusiveMinimum'} & set(s)]
print('edit mutations without a lower bound', len(free), free)

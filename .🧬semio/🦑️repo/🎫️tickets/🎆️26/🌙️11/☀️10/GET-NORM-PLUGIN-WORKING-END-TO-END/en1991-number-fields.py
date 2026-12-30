"""📏️ Lists every number of the EN 1991 snapshot schema with its bounds, field documentation and the smallest value and non-positive counts in the documents of the artifact. Usage: python3 en1991-number-fields.py <subset root>"""
import collections, json, pathlib, re, sys

S = pathlib.Path(sys.argv[1])
d = json.loads((S / '🧬️schema/📸️snapshot/🔣️.json').read_text())
rs = (S / '🧬️schema/📸️snapshot/🦀️.rs').read_text()
snake = lambda s: re.sub(r'([A-Z])', lambda m: '_' + m[1].lower(), s).lstrip('_')
docs, cur, buf = {}, None, []
for l in rs.split('\n'):
    if m := re.match(r'pub struct (\w+)', l):
        cur, buf = m[1], []
    elif l.startswith('}'):
        cur, buf = None, []
    elif l.strip().startswith('///'):
        buf.append(l.strip()[4:])
    elif m := re.match(r'\s+pub (\w+): ', l):
        docs[(cur, m[1])], buf = ' '.join(buf), []
props = {k: v.get('properties', {}) for k, v in d['$defs'].items()}
props['En1991Snapshot'] = d['properties']
refs = {}
for own, pp in props.items():
    for k, v in pp.items():
        r = (v.get('items') or {}).get('$ref') or v.get('$ref')
        if r:
            refs[(own, k)] = r.split('/')[-1]
low, small = collections.defaultdict(collections.Counter), {}


def visit(o, own, tag):
    for k, v in o.items():
        if isinstance(v, bool):
            continue
        if isinstance(v, (int, float)) and k in props[own]:
            small[(own, k)] = min(small.get((own, k), v), v)
            if v <= 0:
                low[(own, k)][tag + (' 0' if v == 0 else ' neg')] += 1
        elif refs.get((own, k)) in props:
            for r in v if isinstance(v, list) else [v]:
                if isinstance(r, dict):
                    visit(r, refs[(own, k)], tag)


def walk(o, tag):
    if isinstance(o, dict):
        if 'snowZone' in o and 'windFaces' in o:
            return visit(o, 'En1991Snapshot', tag)
        for v in o.values():
            walk(v, tag)
    elif isinstance(o, list):
        for v in o:
            walk(v, tag)


for p in S.rglob('*.json'):
    try:
        walk(json.loads(p.read_text()), 'mut' if '🧬️mutations' in str(p) else p.parent.name)
    except (ValueError, OSError):
        continue
for own, pp in props.items():
    fields = [(k, v) for k, v in pp.items() if v.get('type') in ('number', 'integer')]
    if fields:
        print('##', own)
    for k, v in fields:
        b = {x: v[x] for x in ('minimum', 'exclusiveMinimum', 'maximum') if x in v}
        print(' ', k, v['type'][0], b or '', 'min', small.get((own, k)), dict(low[(own, k)]) or '', '|', docs.get((own, snake(k)), '')[:105])

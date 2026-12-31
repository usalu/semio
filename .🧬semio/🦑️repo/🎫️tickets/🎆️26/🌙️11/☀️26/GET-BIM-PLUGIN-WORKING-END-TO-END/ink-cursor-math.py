import json
from pathlib import Path
v = json.loads((Path(__file__).parent / 'ink-cursor-math.json').read_text())
x = v['origin']
lefts = []
for width in v['columns']:
    lefts.append(x)
    x += width
segments = [[point, v['cloud'][(i + 1) % len(v['cloud'])]] for i, point in enumerate(v['cloud'])]
print(json.dumps({'lefts': lefts, 'segments': segments, 'groups': v['groups']}, separators=(',', ':')))

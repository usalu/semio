"""🌾️ The thin parts of the common reed in their own colour: at 1:50 every culm, shoot, leaf, panicle axis and branch and old culm (1:100 keeps its filled outlines: its solids are thinner than the smallest feature of that scale and the rule `volumes-feature` accepts them only filled), which the asset drew as a filled outline under a dark pen wider than the part itself, is drawn as the outline of its body alone, which the solid views paint in the colour of its material. Edits the text of the asset file in place (same order of shapes as the parsed document), so nothing else changes; idempotent."""
import json, re
P = '/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🌳️vegetation/common-reed/🔣️.json'
THIN = {'50': re.compile(r'^(culm|shoot|leaf|rachis|branch|dead-culm)-')}
raw = open(P, encoding='utf8').read()
asset = json.loads(raw)['asset']
order = [(scale, view, shape['id']) for scale, representation in asset['representations'].items() if representation.get('status') == 'authored' for view, shapes in representation['geometry'].items() for shape in shapes]
start = raw.index('"representations":')
pattern = re.compile(r'\{"id":"([^"]+)"[^{}]*"kind":"body","of":\[[^\]]*\]\}')
blocks = list(pattern.finditer(raw, start))
blocks = blocks[:len(order)]
assert [m.group(1) for m in blocks] == [o[2] for o in order], 'the shapes of the text do not follow the document'
out, last, changed = [], 0, 0
for m, (scale, view, ident) in zip(blocks, order):
    block = m.group(0)
    if scale in THIN and THIN[scale].match(ident) and '"filled":true' in block:
        block = block.replace('"filled":true', '"filled":false')
        changed += 1
    out.append(raw[last:m.start()]); out.append(block); last = m.end()
out.append(raw[last:])
text = ''.join(out)
text = text.replace('Culms, leaves and panicle branches are filled outlines, the true projection of their solids', 'Culms, leaves and panicle branches are the outlines of the true projection of their solids, unfilled, so that the solid views draw them in the colour of their material').replace('Halme, Blätter und Rispenäste sind gefüllte Umrisse, die wahre Projektion ihrer Körper', 'Halme, Blätter und Rispenäste sind die Umrisse der wahren Projektion ihrer Körper, ungefüllt, damit die Flächenansichten sie in der Farbe ihres Materials zeichnen')
json.loads(text)
open(P, 'w', encoding='utf8').write(text)
print('unfilled', changed, 'of', len(order))

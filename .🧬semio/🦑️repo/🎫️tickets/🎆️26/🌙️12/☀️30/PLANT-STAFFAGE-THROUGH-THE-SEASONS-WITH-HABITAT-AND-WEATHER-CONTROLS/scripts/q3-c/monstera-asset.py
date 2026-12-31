"""🍃️ Edge-on blades of the potted monstera as thin filled blades: every blade shape the asset drew as an empty outline (a blade seen almost edge-on) is filled in its leaf colour with the pen of its role. Edits the text of the asset file in place, so that nothing else of it changes; idempotent."""
import json, re
P = '/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🌳️vegetation/potted-monstera/🔣️.json'
raw = open(P, encoding='utf8').read()
count = 0
def fill(match):
    global count
    block = match.group(0)
    if '"filled": false' not in block: return block
    count += 1
    return re.sub(r'\n\s*"penMm": [0-9.]+,', '', block.replace('"filled": false', '"filled": true'))
out = re.sub(r'"id": "blade-\d\d",\n(?:\s*"(?:bone|role|filled|tone|region|material|penMm|z)": [^\n]*\n)+', fill, raw)
out = out.replace('a blade seen almost edge-on is drawn as its outline', 'a blade seen almost edge-on is drawn as a thin filled blade').replace('eine fast in Kantenansicht gesehene Spreite ist als Umriss gezeichnet', 'eine fast in Kantenansicht gesehene Spreite ist als dünne gefüllte Spreite gezeichnet')
json.loads(out)
open(P, 'w', encoding='utf8').write(out)
print('filled', count, 'left unfilled', len(re.findall(r'"id": "blade-\d\d",\n(?:\s*"[a-zA-Z]+": [^\n]*\n){0,3}\s*"filled": false', out)))

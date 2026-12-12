import hashlib, json, re, sys
from pathlib import Path

fixture = json.loads(Path(__file__).with_name('ifc4-comment-projection-fixture.json').read_text())
root = Path(sys.argv[1]) / '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🧬️schema/📚️catalog'
express = next(root.glob('*.exp')).read_bytes()
assert hashlib.sha256(express).hexdigest() == fixture['sourceSha256']
source = express.decode('utf-8')
metadata = json.loads((root / '🔣️.json').read_text())

def projected(text, native):
    out, index, level, quoted = [], 0, 0, False
    while index < len(text):
        pair = text[index:index + 2]
        ch = text[index]
        if level:
            if pair == '(*': level += 1; width = 2
            elif pair == '*)': level -= 1; width = 2
            else: width = 1
            if native: out.extend('\n' if c == '\n' else ' ' for c in text[index:index + width])
            index += width
        elif quoted:
            out.append(ch); index += 1
            if ch == "'":
                if text[index:index + 1] == "'": out.append("'"); index += 1
                else: quoted = False
        elif ch == "'": quoted = True; out.append(ch); index += 1
        elif pair == '(*':
            level = 1
            if native: out.append('  ')
            index += 2
        elif pair == '--':
            end = text.find('\n', index)
            if end < 0: end = len(text)
            out.append(' ' * (end - index) if native else text[index:end]); index = end
        else: out.append(ch); index += 1
    assert not level and not quoted
    return ''.join(out).strip()

for case in fixture['cases']:
    kind, key, name = case['kind'], case['key'], case['name']
    marker = re.search(r'\b(?:ENTITY|FUNCTION)\s+' + re.escape(name) + r'\b', source, re.I)
    assert marker
    end = source.index('END_ENTITY;' if kind == 'entity' else 'END_FUNCTION;', marker.end())
    body = source[marker.end():end]
    if kind == 'entity': body = body.split(':=', 1)[1].split(';', 1)[0]
    assert body == case['source']
    retained = metadata['entities'][key]['derived'][0]['expression'] if kind == 'entity' else metadata['functions'][key]
    component = '🏢️entities/04' if kind == 'entity' else '⚙️functions/00'
    lines = (root / '🧩️components' / component / '🦀️.rs').read_text().splitlines()
    prefix = ('entities' if kind == 'entity' else 'functions') + '.insert("' + key + '"'
    line = next(line for line in lines if line.startswith(prefix))
    values = [json.loads(m.group()) for m in re.finditer(r'"(?:\\.|[^"\\])*"', line)]
    constructor = values[28 if kind == 'entity' else 1]
    assert retained == case['metadata'] == projected(body, False), key + ': metadata'
    assert constructor == case['native'] == projected(body, True), key + ': native'
    assert retained != constructor
print('IFC4: four source-derived metadata and native values match exactly')

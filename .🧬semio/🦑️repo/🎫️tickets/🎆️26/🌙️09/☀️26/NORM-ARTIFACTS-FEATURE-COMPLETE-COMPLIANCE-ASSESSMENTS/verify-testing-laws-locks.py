from pathlib import Path
import tomllib
roots = ['🧰️framework', '✏️s', '🌎️hub', '♻️mit-bestand', '🎓️teaching', '🏢️semio-tech', '👴️leutwiler', '🧪️tests']
paths = [Path('Cargo.lock')] + [p for root in roots for p in Path(root).rglob('Cargo.lock')]
checked = 0
for path in paths:
    doc = tomllib.loads(path.read_text())
    laws = [p for p in doc.get('package', []) if p['name'] == 'semio-plugin-testing-laws']
    if not laws:
        continue
    hashes = [p for p in doc['package'] if p['name'] == 'semio-framework-hash']
    assert len(laws) == len(hashes) == 1, path
    assert laws[0]['dependencies'].count('semio-framework-hash') == 1, path
    checked += 1
print(f'{checked} testing-laws lock records parse with one local hash edge')

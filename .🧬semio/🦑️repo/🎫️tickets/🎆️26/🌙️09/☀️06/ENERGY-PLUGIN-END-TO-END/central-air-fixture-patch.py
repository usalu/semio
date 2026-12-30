import difflib, hashlib, json, pathlib, re

root = pathlib.Path.cwd()
ticket = root / '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END'
manifest = json.loads((ticket / '🗑️generated/central-air-fixture-manifest.json').read_text())
assert not manifest['failures']
out = []
for row in manifest['rows']:
    path = root / row['path']
    original = path.read_text()
    assert hashlib.sha256(original.encode()).hexdigest() == row['sha256'], row['path']
    hits = list(re.finditer(r'"plant_loops"\s*:', original))
    assert len(hits) == 1, row['path']
    index = hits[0].start()
    prefix = original[original.rfind('\n', 0, index) + 1:index]
    separator = '\n' + prefix if not prefix.strip(' \t') else ''
    changed = original[:index] + '"air_system_designs": [],' + separator + original[index:]
    before, after = json.loads(original), json.loads(changed)
    assert after['model'].pop('air_system_designs') == [] and after == before
    out.extend(difflib.unified_diff(original.splitlines(keepends=True), changed.splitlines(keepends=True), fromfile='a/'+row['path'], tofile='b/'+row['path'], n=1))
(ticket / 'central-air-fixture-recovery.patch').write_text(''.join(out))
print('Prepared reversible patch for', len(manifest['rows']), 'models; no source files written')

import json, re, sys, tomllib
from pathlib import Path

cut, patch = Path(sys.argv[1]), Path(sys.argv[2])
lines = patch.read_text().splitlines(keepends=True)
outputs = {}; i = 0
while i < len(lines):
    assert lines[i].startswith('--- a/') and lines[i+1].startswith('+++ b/')
    path = lines[i][6:].rstrip('\n'); assert lines[i+1][6:].rstrip('\n') == path
    original = (cut / path).read_text().splitlines(keepends=True); i += 2; result = []; offset = 0
    while i < len(lines) and lines[i].startswith('@@ '):
        match = re.match(r'@@ -(\d+),(\d+) \+(\d+),(\d+) @@',lines[i]); assert match
        start = int(match.group(1))-1; result += original[offset:start]; offset = start; i += 1
        while i < len(lines) and not lines[i].startswith("--- ") and lines[i][:1] in (' ', '+', '-'):
            kind, content = lines[i][0], lines[i][1:]
            if kind in (' ', '-'): assert original[offset] == content; offset += 1
            if kind in (' ', '+'): result.append(content)
            i += 1
    result += original[offset:]; outputs[path] = ''.join(result)
assert len(outputs) == 3
data_path = next(p for p in outputs if p.endswith('📚️catalog/data.rs'))
manifest_path = next(p for p in outputs if p.endswith('📚️catalog/📦️packages/🦀️rust/Cargo.toml'))
lock_path = next(p for p in outputs if p.endswith('🏗️ifc/Cargo.lock'))
assert 'embedded_catalog(include_bytes!("catalog.ifcpack"))' in outputs[data_path]
manifest = tomllib.loads(outputs[manifest_path]); assert set(manifest['dependencies']) == {'semio-s-artifact-stdio-ifc-declarations'}
lock = tomllib.loads(outputs[lock_path]); parent = next(p for p in lock['package'] if p['name']=='semio-s-artifact-stdio-ifc2x3-catalog')
assert parent['dependencies'] == ['semio-s-artifact-stdio-ifc-declarations']
assert len([p for p in lock['package'] if re.fullmatch(r'semio-s-artifact-stdio-ifc2x3-catalog-(entities|types|functions|rules)-\d+',p['name'])]) == 10
print(json.dumps({'filesVerified':len(outputs),'parentDependencies':parent['dependencies'],'workspaceShardPackagesStillPresent':10,'sourceBytes':len(outputs[data_path].encode())},sort_keys=True))

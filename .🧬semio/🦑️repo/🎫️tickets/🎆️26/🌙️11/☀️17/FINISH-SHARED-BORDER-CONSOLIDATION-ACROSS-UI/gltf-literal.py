from pathlib import Path, PurePosixPath
import json
root=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf')
fixture=next(root.rglob('🔗️external-resources/🔣️.json'))
rows=json.loads(fixture.read_text())['uris']['literal']
for path,expected in rows:
 valid=bool(path) and not any(ch in path for ch in ('\\',':','\0')) and not path.startswith('/') and '..' not in path.split('/') and str(PurePosixPath(path))==path
 assert valid==expected,(path,expected)
print(f'Pathlib independently validated {len(rows)} literal paths')

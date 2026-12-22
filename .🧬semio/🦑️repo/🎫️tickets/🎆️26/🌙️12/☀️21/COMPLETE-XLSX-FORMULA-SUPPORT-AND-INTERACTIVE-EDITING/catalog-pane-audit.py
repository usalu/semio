"""🔎️ Compare authored playground rows with the dashboard publication."""
import json
from pathlib import Path
import tomllib

root = Path(__file__).resolve().parents[7]
published = json.loads((root / '✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🚀️playgrounds.json').read_text())
by_variant = {row['variant']: row for row in published}
rows = []
errors = []
for tree in ['🌎️hub/🧩️compositions', '✏️s/🔌️plugins']:
    for file in (root / tree).rglob('Cargo.toml'):
        if any(part in ('target', 'node_modules', '🤖️generated') for part in file.parts):
            continue
        try:
            data = tomllib.loads(file.read_text())
        except (OSError, ValueError) as error:
            errors.append((str(file.relative_to(root)), str(error)))
            continue
        metadata = data.get('package', {}).get('metadata', {}).get('semio', {})
        for item in metadata.get('playground', []):
            if item.get('app', '').endswith('#editor'):
                rows.append((item['variant'], item['app'], str(file.relative_to(root))))
missing = [row for row in rows if row[0] not in by_variant]
mismatch = [row for row in rows if row[0] in by_variant and by_variant[row[0]].get('app') != row[1]]
print(json.dumps({'authored_editor_rows':len(rows),'published_playgrounds':len(published),'missing':missing,'mismatch':mismatch,'parse_errors':errors}, ensure_ascii=False))

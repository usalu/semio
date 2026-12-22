from collections import defaultdict
from datetime import datetime, timezone
from hashlib import sha256
from pathlib import Path
import json

ticket = Path(__file__).parent
targets = {}
for line in (ticket / 'pending-inventory.md').read_text().splitlines():
    if line.startswith('- unlocated: `'):
        parts = line.split('`')
        targets.setdefault(parts[1], set()).add(parts[3])
rows = defaultdict(list)
for line in Path('.cache/f/unpublished-edits.jsonl').read_text().splitlines():
    row = json.loads(line)
    if row['path'] in targets:
        rows[row['path']].append(row)
conflicts = json.loads(Path('.cache/f/conflicts.json').read_text()).get('conflicts', [])
report = ['# Pending version lineage', '', 'Times and hashes are observations, not proof that later content includes an earlier edit.', '']
for path, hashes in targets.items():
    report.append(f'## `{path}`')
    try:
        data = Path(path).read_bytes()
        report.append(f'Current SHA-256: `{sha256(data).hexdigest()}`; current mtime: {datetime.fromtimestamp(Path(path).stat().st_mtime, timezone.utc).isoformat()}')
    except OSError as error:
        report.append(f'Current file unavailable: {error}')
    for row in rows[path]:
        local = row['local']['sha256']
        when = datetime.fromtimestamp(row['atMs'] / 1000, timezone.utc).isoformat()
        report.append(f'- {when}: `{local}` ({row["reason"]}, {"unlocated" if local in hashes else "other"}); winner `{row.get("winner", {}).get("sha256")}`')
    for row in conflicts:
        if row.get('path') == path:
            report.append(f'- Conflict: loser `{row.get("loserSha256")}` winner `{row.get("winnerSha256")}`, retrievable={row.get("retrievable")}')
    report.append('')
(ticket / 'pending-lineage.md').write_text('\n'.join(report) + '\n')
print(f'Wrote lineage for {len(targets)} paths.')

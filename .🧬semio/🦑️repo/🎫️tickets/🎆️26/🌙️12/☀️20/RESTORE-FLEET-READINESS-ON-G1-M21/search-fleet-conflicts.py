from pathlib import Path
import json

ticket = Path(__file__).parent
targets = {line.split('`')[3] for line in (ticket / 'pending-inventory.md').read_text().splitlines() if line.startswith('- unlocated: `')}
root = Path('/Volumes/semio-store/v1/origins')
report = ['# Fleet conflict-record search', '', 'A conflict record identifies reported history, not proof that its bytes remain retrievable.', '']
files = matches = 0
for origin in sorted(root.iterdir()):
    file = origin / 'conflicts.json'
    try:
        data = json.loads(file.read_text())
        rows = data.get('conflicts', []) if isinstance(data, dict) else data
        if not isinstance(rows, list):
            raise ValueError('conflict list is not an array')
        files += 1
        for row in rows:
            if not isinstance(row, dict):
                continue
            if not targets.intersection(str(value) for value in row.values()):
                continue
            report.append(f'- `{origin.name}`: `{json.dumps(row, ensure_ascii=False)}`')
            matches += 1
        print(f'{origin.name}: {len(rows)} records; {matches} matches so far', flush=True)
    except FileNotFoundError:
        print(f'{origin.name}: no conflict record', flush=True)
    except (OSError, ValueError) as error:
        report.append(f'- Could not read `{file}`: {error}')
        print(f'{origin.name}: read failed', flush=True)
report.append(f'\nRead {files} conflict files; found {matches} matching records.')
(ticket / 'fleet-conflict-search.md').write_text('\n'.join(report) + '\n')
print(report[-1], flush=True)

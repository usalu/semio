from pathlib import Path
import json

ticket = Path(__file__).parent
targets = {line.split('`')[3] for line in (ticket / 'pending-inventory.md').read_text().splitlines() if line.startswith('- unlocated: `')}
needles = [value.encode() for value in targets]
root = Path('/Volumes/semio-store/v1/origins')
report = ['# Retained journal search', '', 'Only the segments readable during this pass were searched; absence is not proof that an event never existed.', '']
files = matches = 0
for origin in sorted(root.iterdir()):
    segments = origin / 'segments'
    if not segments.is_dir():
        continue
    origin_files = 0
    for file in sorted(segments.glob('*.jsonl')):
        try:
            with file.open('rb') as stream:
                for line in stream:
                    if not any(needle in line for needle in needles):
                        continue
                    try:
                        row = json.loads(line)
                    except (ValueError, UnicodeError):
                        report.append(f'- Invalid matching line in `{file}`')
                        continue
                    report.append(f'- `{origin.name}/{file.name}`: `{json.dumps(row, ensure_ascii=False)}`')
                    matches += 1
            files += 1
            origin_files += 1
        except OSError as error:
            report.append(f'- Could not read `{file}`: {error}')
    print(f'{origin.name}: {origin_files} segments checked; {matches} matches so far', flush=True)
report.append(f'\nChecked {files} segments; found {matches} matching lines.')
(ticket / 'journal-search.md').write_text('\n'.join(report) + '\n')
print(report[-1], flush=True)

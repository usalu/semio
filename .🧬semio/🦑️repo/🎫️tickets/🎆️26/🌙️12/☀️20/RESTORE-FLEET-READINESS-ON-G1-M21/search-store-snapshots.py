from pathlib import Path
import time

ticket = Path(__file__).parent
targets = {line.split('`')[3].encode() for line in (ticket / 'pending-inventory.md').read_text().splitlines() if line.startswith('- unlocated: `')}
root = Path('/Volumes/semio-store/v1/snapshots')
now = int(time.time() * 1000)
snapshots = {}
for origin in root.iterdir():
    if not origin.is_dir():
        continue
    for path in origin.iterdir():
        try:
            stamp = int(path.name.split('-', 1)[0])
        except ValueError:
            continue
        if now - 24 * 3600000 <= stamp <= now:
            snapshots.setdefault(path.name, []).append(path)
report = ['# Retained manifest snapshot search', '', 'A matching hash in a manifest is metadata; it does not establish that its content blob remains available. Only snapshots timestamped within the preceding 24 hours were searched.', '']
searched = matches = failures = 0
for name, copies in sorted(snapshots.items()):
    done = False
    for path in copies:
        try:
            seen = set()
            tail = b''
            offset = 0
            with path.open('rb') as stream:
                while True:
                    block = stream.read(4 * 1024 * 1024)
                    if not block:
                        break
                    data = tail + block
                    base = offset - len(tail)
                    for target in targets:
                        at = data.find(target)
                        while at >= 0:
                            absolute = base + at
                            if absolute not in seen:
                                seen.add(absolute)
                                snippet = data[max(0, at - 600):min(len(data), at + 300)].decode('utf-8', errors='replace')
                                report.append(f'- `{path}` offset {absolute}, hash `{target.decode()}`: `{snippet}`')
                                matches += 1
                            at = data.find(target, at + len(target))
                    offset += len(block)
                    tail = data[-4096:]
            searched += 1
            done = True
            print(f'{name}: checked; {matches} matches so far', flush=True)
            break
        except OSError as error:
            report.append(f'- Could not fully read `{path}`: {error}')
    if not done:
        failures += 1
report.append(f'\nChecked {searched} of {len(snapshots)} unique snapshots, with {matches} matches and {failures} snapshots unreadable in all listed copies.')
(ticket / 'store-snapshot-search.md').write_text('\n'.join(report) + '\n')
print(report[-1], flush=True)

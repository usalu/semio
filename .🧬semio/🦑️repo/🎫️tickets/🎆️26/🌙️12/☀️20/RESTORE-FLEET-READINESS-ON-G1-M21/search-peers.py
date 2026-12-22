from concurrent.futures import ThreadPoolExecutor, as_completed
from hashlib import sha256
from pathlib import Path
import base64
import json
import subprocess
import sys

ticket = Path(__file__).parent
lines = (ticket / 'pending-inventory.md').read_text().splitlines()
targets = {}
for line in lines:
    if line.startswith('- unlocated: `'):
        parts = line.split('`')
        targets.setdefault(parts[1], set()).add(parts[3])
request = json.dumps({'paths': list(targets)}, ensure_ascii=False)
peers = ['g1-server'] + [f'g1-m{i:02}' for i in [1, 2, 3, 4, 6, 7, 8, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20, 22]]
if len(sys.argv) > 1:
    peers = sys.argv[1:]
archive = ticket / '🗑️generated' / 'pending-blobs'
archive.mkdir(parents=True, exist_ok=True)

def probe(peer):
    result = subprocess.run(['repo', 'fleet', 'mesh', 'call', peer, 'read', '--input=' + request, '--json'], capture_output=True, text=True, timeout=90)
    for line in result.stdout.splitlines():
        if line.startswith('{'):
            data = json.loads(line)
            return peer, data.get('result', {}).get('rows', []), data.get('result', {}).get('rest', [])
    return peer, [], ['request failed']

matches, failures = [], []
with ThreadPoolExecutor(max_workers=4) as pool:
    futures = [pool.submit(probe, peer) for peer in peers]
    for future in as_completed(futures):
        try:
            peer, rows, rest = future.result()
            failures.extend(f'{peer}: {item}' for item in rest)
            for row in rows:
                if row.get('sha256') not in targets.get(row.get('path'), set()) or 'base64' not in row:
                    continue
                data = base64.b64decode(row['base64'])
                digest = sha256(data).hexdigest()
                if digest != row['sha256']:
                    continue
                dest = archive / digest
                if not dest.exists():
                    with dest.open('xb') as stream:
                        stream.write(data)
                matches.append(f'{peer}: {row["path"]} {digest}')
            print(f'{peer}: {len(rows)} rows, {len(rest)} remaining', flush=True)
        except Exception as error:
            failures.append(str(error))
with (ticket / 'peer-search.md').open('a') as report:
    report.write('\n## Search: ' + ', '.join(peers) + '\n\n' + '\n'.join('- ' + item for item in matches) + '\n\nFailures or remaining paths:\n\n' + '\n'.join('- ' + item for item in failures) + '\n')
print(f'{len(matches)} exact matches; {len(failures)} incomplete requests', flush=True)

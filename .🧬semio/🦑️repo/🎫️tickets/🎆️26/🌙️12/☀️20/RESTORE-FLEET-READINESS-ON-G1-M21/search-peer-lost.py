from concurrent.futures import ThreadPoolExecutor, as_completed
from hashlib import sha256
from pathlib import Path
import base64
import json
import os
import subprocess
import tempfile

ticket = Path(__file__).parent
targets = {line.split('`')[3] for line in (ticket / 'pending-inventory.md').read_text().splitlines() if line.startswith('- unlocated: `')}
archive = ticket / '🗑️generated' / 'pending-blobs'
archive.mkdir(parents=True, exist_ok=True)
peers = ['g1-server'] + [f'g1-m{i:02}' for i in [1, 2, 4, 5, 6, 7, 8, 10, 11, 12, 13, 14, 15, 16, 17, 20, 22]]

def call(peer, request):
    result = subprocess.run(['repo', 'fleet', 'mesh', 'call', peer, 'lost', '--input=' + json.dumps(request), '--json'], capture_output=True, text=True, timeout=60)
    line = next((line for line in result.stdout.splitlines() if line.startswith('{')), None)
    if line is None:
        raise ValueError(f'no structured answer; exit {result.returncode}')
    answer = json.loads(line)
    if not answer.get('ok'):
        raise ValueError(str(answer.get('reason') or answer.get('error') or answer.get('notice'))[:300])
    return answer['result']

def save(row, peer):
    answer = call(peer, {'op': 'read', 'rounds': [row['round']]})
    found = answer.get('rows', [])
    if len(found) != 1 or 'base64' not in found[0]:
        raise ValueError(f'round read refused: {found}')
    data = base64.b64decode(found[0]['base64'], validate=True)
    digest = sha256(data).hexdigest()
    if digest != row['sha256']:
        raise ValueError(f'hash mismatch for {row["round"]}')
    destination = archive / digest
    fd, temp = tempfile.mkstemp(prefix='peer-', dir=archive)
    try:
        with os.fdopen(fd, 'wb') as stream:
            stream.write(data)
            stream.flush()
            os.fsync(stream.fileno())
        try:
            os.link(temp, destination)
        except FileExistsError:
            pass
        if sha256(destination.read_bytes()).hexdigest() != digest:
            raise ValueError(f'existing recovery copy is corrupt: {destination}')
    finally:
        os.unlink(temp)
    return f'{peer}: `{digest}` from round `{row["round"]}`, path `{row.get("path")}`'

def search(peer):
    cursor = None
    seen = set()
    pages = rows = invalid = 0
    matches = []
    try:
        while True:
            request = {'op': 'list', 'limit': 200}
            if cursor is not None:
                request['after'] = cursor
            result = call(peer, request)
            pages += 1
            for row in result.get('rows', []):
                rows += 1
                if row.get('error'):
                    invalid += 1
                if row.get('sha256') in targets:
                    matches.append(save(row, peer))
            next_cursor = result.get('next')
            print(f'{peer}: {pages} pages, {rows} rounds, {len(matches)} matches', flush=True)
            if not next_cursor:
                return peer, pages, rows, invalid, matches, None
            if next_cursor in seen:
                raise ValueError('repeated pagination cursor')
            seen.add(next_cursor)
            cursor = next_cursor
    except (OSError, ValueError, subprocess.TimeoutExpired) as error:
        return peer, pages, rows, invalid, matches, str(error)

results = []
with ThreadPoolExecutor(max_workers=3) as pool:
    for future in as_completed([pool.submit(search, peer) for peer in peers]):
        results.append(future.result())
report = ['# Peer lost-round search', '', 'Read-only paged round listings; legacy entries without a round manifest were not searched. m03 refused the verb in a separate probe; m18 was already waiting on a gate request. A listing can change while paged.', '']
for peer, pages, rows, invalid, matches, error in sorted(results):
    report.append(f'- {peer}: {pages} pages, {rows} rounds, {invalid} invalid manifests, {len(matches)} exact matches' + (f'; incomplete: {error}' if error else '; complete'))
    report.extend('  - ' + item for item in matches)
(ticket / 'peer-lost-search.md').write_text('\n'.join(report) + '\n')
print(f'Finished {len(results)} peers; {sum(len(row[4]) for row in results)} matches.', flush=True)

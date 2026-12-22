from hashlib import sha256
from pathlib import Path
import subprocess

ticket = Path(__file__).parent
targets = {}
for line in (ticket / 'pending-inventory.md').read_text().splitlines():
    if line.startswith('- unlocated: `'):
        parts = line.split('`')
        targets.setdefault(parts[1], set()).add(parts[3])
archive = ticket / '🗑️generated' / 'pending-blobs'
archive.mkdir(parents=True, exist_ok=True)
report = ['# Search of local Git history', '']
for path, hashes in targets.items():
    result = subprocess.run(['repo', 'tools', 'exec', 'git', '--', 'log', '--all', '--format=%H', '--', path], capture_output=True, timeout=300)
    if result.returncode:
        report.append(f'- `{path}`: history query failed: {result.stderr.decode(errors="replace")[:500]}')
        continue
    commits = result.stdout.decode().splitlines()
    found = set()
    failed = 0
    for commit in commits:
        content = subprocess.run(['repo', 'tools', 'exec', 'git', '--', 'show', f'{commit}:{path}'], capture_output=True, timeout=120)
        if content.returncode:
            failed += 1
            continue
        digest = sha256(content.stdout).hexdigest()
        if digest in hashes:
            destination = archive / digest
            if not destination.exists():
                with destination.open('xb') as stream:
                    stream.write(content.stdout)
            found.add(digest)
    report.append(f'- `{path}`: {len(commits)} commits, {failed} content reads failed, {len(found)} exact matches: {", ".join(sorted(found)) or "none"}')
    print(report[-1], flush=True)
(ticket / 'history-search.md').write_text('\n'.join(report) + '\n')

import concurrent.futures
import hashlib
import json
from pathlib import Path
import urllib.request

root = Path.cwd()
ticket = root / '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️01/VERIFY-REPOSITORY-FEATURES-END-TO-END'
manifest = json.loads((root / '🧰️framework/🛍️products/📓️print/🔨️modules/🖨️tectonic-template-compilation/📚️bundle/🔒️dependencies.json').read_text())
out = ticket / '🗑️generated/course-pdf-private/tex'
out.mkdir(parents=True, exist_ok=True)

def fetch(row):
    start, size, name = row['offset'], row['bytes'], row['name']
    dest = out / name
    if dest.exists() and hashlib.sha256(dest.read_bytes()).hexdigest() == row['sha256']:
        return size
    if size:
        end = start + size - 1
        req = urllib.request.Request(manifest['url'], headers={'Range': f'bytes={start}-{end}', 'User-Agent': 'curl/8.7.1'})
        with urllib.request.urlopen(req, timeout=15) as response:
            if response.status != 206 or response.headers.get('Content-Range') != f"bytes {start}-{end}/{manifest['archiveBytes']}":
                raise ValueError(f'{name}: unexpected HTTP range')
            data = response.read(size + 1)
    else:
        data = b''
    if len(data) != size or hashlib.sha256(data).hexdigest() != row['sha256']:
        raise ValueError(f'{name}: length or digest mismatch')
    dest.write_bytes(data)
    return size

with concurrent.futures.ThreadPoolExecutor(max_workers=4) as executor:
    total = 0
    for count, size in enumerate(executor.map(fetch, manifest['files']), 1):
        total += size
        if count % 50 == 0:
            print(f'{count}/{len(manifest["files"])} files, {total} bytes verified', flush=True)
print(f'Verified {count} files, {total} bytes; private inputs only, no publication receipt', flush=True)

from pathlib import Path
import hashlib, json, os, zipfile

root = Path.cwd()
ticket = root / '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/RESTORE-FLEET-WORKER-G1-M18-READINESS'
registry = json.loads((root / '🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/🗂️registry/🔣️.json').read_text())
runtime = registry['runtimes']['bun']
row = next(item for item in runtime['distributions'] if item['platform'] == 'darwin' and item['arch'] == 'arm64' and item['libc'] == 'any')
archive = Path('/Volumes/semio-store/v1/fleet/fetch') / row['sha256'][:2] / row['sha256']
def read_stable(path):
    with path.open('rb') as file:
        before = os.fstat(file.fileno())
        digest = hashlib.file_digest(file, 'sha256').hexdigest()
        after = os.fstat(file.fileno())
    if (before.st_dev,before.st_ino,before.st_size,before.st_mtime_ns) != (after.st_dev,after.st_ino,after.st_size,after.st_mtime_ns):
        raise ValueError(f'file changed while hashing: {path}')
    return digest, before.st_size
archive_hash, archive_size = read_stable(archive)
if archive_hash != row['sha256'] or archive_size != row['bytes']:
    raise ValueError('pinned archive does not match registry')
member = row['archive'][:-4] + '/bun'
with zipfile.ZipFile(archive) as compressed:
    found = [item for item in compressed.infolist() if item.filename == member]
    if len(found) != 1 or found[0].file_size > runtime['download']['maximumExtractedBytes']:
        raise ValueError('archive member missing, duplicated, or too large')
    with compressed.open(found[0]) as stream:
        extracted = hashlib.file_digest(stream, 'sha256').hexdigest()
    extracted_size = found[0].file_size
selected = Path.home() / 'Library/Caches/semio/runtimes/bun' / row['sha256']
tools = root / '.cache/b/t/m/bun' / row['sha256']
receipt_path = selected / '.toolchain.json'
if receipt_path.is_symlink() or not receipt_path.is_file():
    raise ValueError('physical runtime receipt required')
receipt = json.loads(receipt_path.read_text())
if receipt['archive'] != archive_hash or receipt['executable'] != extracted or receipt.get('bytes') != extracted_size:
    raise ValueError('runtime receipt does not bind extracted archive member')
for folder in (selected,tools):
    executable = folder / 'bun'
    if executable.is_symlink() or not executable.is_file() or read_stable(executable) != (extracted,extracted_size):
        raise ValueError(f'executable differs from pinned archive: {folder}')
print('Pinned archive and both physical executables independently match:',archive_hash,extracted,extracted_size)
(ticket/'📝️bun-receipt-audit.md').write_text('# Bun Receipt Audit\n\nThe fleet archive matches the checked-in darwin-arm64 registry digest and byte count. Its single expected Bun member was extracted in memory and hashed, with ZIP integrity checked by the standard library. The physical machine-tool and user-runtime executables both match that member in digest and byte count. The existing physical user-runtime receipt binds the same archive, executable and length. No runtime or receipt was changed by this audit.\n\nArchive: `'+archive_hash+'`\n\nExecutable: `'+extracted+'` ('+str(extracted_size)+' bytes)\n')

from pathlib import Path
import hashlib, os, shutil, subprocess

ticket = Path(__file__).resolve().parent
generated = ticket / '🗑️generated'
mount = Path('/Users/ueli/.l/o/3f08/x/p-d3308c31/m')
runs = mount / 'components/runs'
device = 16777259
current = (generated / 'raster-react-2201.log').read_text()
assert f'{runs}/wOBtCKp:' in current and '4.00 GiB this operation needs' in current
assert mount.stat().st_dev == device and generated.stat().st_dev != device
assert (runs / 'wOBtCKp/w/0adbaf667ce3598a0b625520/component.wasm').stat().st_size == 339428735
def free_mib():
    usage = os.statvfs(mount)
    return usage.f_bavail * usage.f_frsize // 1048576

def digest(path):
    with path.open('rb') as raw:
        return hashlib.file_digest(raw, 'sha256').hexdigest()

before = free_mib()
relocated = []
if before < 4096:
    for generation, launch in [('w42sYq4', '1846'), ('wsZlPSA', '2110')]:
        owner = (generated / f'raster-react-{launch}.log').read_text()
        assert f'{runs}/{generation}:' in owner and 'SIGINT' in owner
        logs = runs / generation / 'l'
        assert logs.resolve() == logs and logs.stat().st_dev == device
        held = subprocess.run(['lsof', '-Fn', '+D', str(logs)], capture_output=True, timeout=8)
        assert held.returncode == 1 and not held.stdout and not held.stderr
        for name in ('cargo-prototype-00-lean.jsonl', 'cargo-prototype-00-lean.log'):
            source = logs / name
            if free_mib() >= 4096:
                break
            destination = generated / f'raster-retired-{generation}-{name}'
            if not source.exists() and destination.is_file():
                continue
            status = source.lstat()
            assert source.is_file() and not source.is_symlink() and status.st_nlink == 1 and status.st_dev == device
            if not destination.exists():
                with source.open('rb') as reader, destination.open('xb') as writer:
                    shutil.copyfileobj(reader, writer, 1048576)
            confirm = source.lstat()
            fields = ('st_dev', 'st_ino', 'st_size', 'st_mtime_ns', 'st_ctime_ns', 'st_nlink')
            assert digest(source) == digest(destination) and all(getattr(confirm, key) == getattr(status, key) for key in fields)
            source.unlink()
            relocated.append((generation, name, status.st_size))
after = free_mib()
print({'beforeMiB': before, 'afterMiB': after, 'relocated': relocated})

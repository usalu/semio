"""🔎 Read the previously linked Cargo unit tree and explain direct source freshness."""
import argparse
import json
from pathlib import Path
import struct


def paths(image, target):
    with image.open('rb') as handle:
        if handle.read(6) != bytes.fromhex('01000000ff01'):
            raise ValueError(f'Unexpected Cargo dep-info header in {image.name}')
        count, = struct.unpack('<I', handle.read(4))
        for _ in range(count):
            tag, length = struct.unpack('<BI', handle.read(5))
            raw = Path(handle.read(length).decode())
            if handle.read(1) != b'\0' or tag != 1:
                raise ValueError('This observation requires mtime-based target dep-info')
            yield target / raw


def read_mtime(path):
    try:
        return path.stat().st_mtime_ns
    except (FileNotFoundError, NotADirectoryError):
        return None


parser = argparse.ArgumentParser()
parser.add_argument('target', type=Path)
parser.add_argument('bin_fingerprint')
options = parser.parse_args()
registry = options.target / 'release/.fingerprint'
records = {}
for fingerprint in registry.glob('*/*.json'):
    payload = fingerprint.with_suffix('')
    if payload.is_file() and payload.stat().st_size == 16:
        records[payload.read_text()] = fingerprint
seen = {}
missing = set()


def visit(path):
    if path in seen:
        return seen[path]['needsBuild']
    info = json.loads(path.read_bytes())
    dirty, unknown, dirty_dependencies = [], [], []
    for key, name, _, digest in info['deps']:
        fingerprint = records.get(digest.to_bytes(8, 'little').hex())
        if fingerprint is None:
            missing.add((key, name, digest))
            unknown.append(name)
        elif visit(fingerprint):
            dirty_dependencies.append(name)
    compiled = read_mtime(path.parent / 'invoked.timestamp')
    checked = 0
    for item in info['local']:
        dep = item.get('CheckDepInfo')
        if dep is None:
            if 'RerunIfChanged' in item:
                unknown.append('build-script output and sentinels')
            continue
        try:
            for source in paths(options.target / dep['dep_info'], options.target):
                checked += 1
                modified = read_mtime(source)
                if modified is None or compiled is None or modified > compiled:
                    dirty.append(str(source.resolve()))
        except (ValueError, FileNotFoundError) as error:
            unknown.append(str(error))
    seen[path] = {'unit': path.parent.name, 'kind': path.stem, 'profile': info['profile'],
                  'rustflags': info['rustflags'], 'checked': checked, 'direct': dirty,
                  'dirtyDependencies': dirty_dependencies, 'unknown': unknown,
                  'needsBuild': bool(dirty or dirty_dependencies)}
    return seen[path]['needsBuild']


visit(registry / options.bin_fingerprint / 'bin-repo.json')
print(json.dumps({'recordedUnits': len(seen), 'missingDependencies': sorted(missing),
                  'directlyDirtyUnits': sum(bool(row['direct']) for row in seen.values()),
                  'affectedUnits': sum(row['needsBuild'] for row in seen.values()),
                  'units': list(seen.values())}, ensure_ascii=False, indent=2))

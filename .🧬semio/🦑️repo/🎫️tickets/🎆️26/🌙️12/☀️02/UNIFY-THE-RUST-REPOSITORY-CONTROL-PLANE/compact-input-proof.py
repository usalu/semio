"""💾️ Verify and compact the private input-proof image after all owners release it."""

import argparse
import hashlib
import json
from pathlib import Path
import plistlib
import shutil
import stat
import subprocess

TICKET = Path(__file__).resolve().parent
IMAGE = TICKET / '🗑️generated' / 'graph-state.sparseimage'
MOUNT = Path('/Volumes/semio-input-proof')
UUID = '2E5920B0-36CA-4994-B7C8-4FDBFC22FB28'
HDIUTIL = '/usr/bin/hdiutil'
WITNESSES = ('o/.profile', 'rt/.profile', 'test-deps-c1232bc522/receipt.json')


def require(condition, message):
    if not condition:
        raise RuntimeError(message)


def read_plist(command):
    return plistlib.loads(subprocess.check_output(command, timeout=15))


def observe():
    image = IMAGE.lstat()
    require(stat.S_ISREG(image.st_mode), 'Expected physical ticket image')
    mounted = read_plist(['/usr/sbin/diskutil', 'info', '-plist', MOUNT])
    require(mounted['VolumeUUID'] == UUID and mounted['FilesystemName'] == 'Case-sensitive APFS'
            and not mounted['GlobalPermissionsEnabled'], 'Unexpected input-proof volume')
    images = read_plist([HDIUTIL, 'info', '-plist'])['images']
    entities = [(attachment['image-path'], entity['dev-entry']) for attachment in images
                for entity in attachment['system-entities'] if entity.get('mount-point') == str(MOUNT)]
    require(entities == [(str(IMAGE), '/dev/' + mounted['DeviceIdentifier'])],
            'Mount is not uniquely bound to the private image')
    mounts = subprocess.check_output(['/sbin/mount'], timeout=15, text=True).splitlines()
    require(not any(f' on {MOUNT}/' in line for line in mounts), 'Nested mount under input-proof')
    witnesses = {}
    for relative in WITNESSES:
        path = MOUNT / relative
        require(path.resolve() == path and stat.S_ISREG(path.lstat().st_mode),
                f'Expected physical witness {relative}')
        witnesses[relative] = hashlib.sha256(path.read_bytes()).hexdigest()
    return dict(uuid=UUID, device=mounted['DeviceIdentifier'], imageDevice=image.st_dev,
                imageInode=image.st_ino, allocatedBytes=image.st_blocks * 512,
                hostFreeBytes=shutil.disk_usage(IMAGE.parent).free, witnesses=witnesses)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--compact', action='store_true')
    args = parser.parse_args()
    before = observe()
    busy = subprocess.run(['/usr/sbin/lsof', '-nP', '+f', '--', MOUNT], capture_output=True,
                          timeout=15, text=True)
    idle = busy.returncode == 1 and not busy.stdout and not busy.stderr
    print(json.dumps(dict(before=before, idle=idle, lsof=busy.stdout + busy.stderr)), flush=True)
    if not args.compact:
        return
    require(idle, 'Input-proof has holders or lsof could not verify it')
    subprocess.run([HDIUTIL, 'detach', MOUNT], check=True, timeout=45)
    try:
        subprocess.run([HDIUTIL, 'compact', IMAGE], check=True, timeout=300)
    finally:
        subprocess.run([HDIUTIL, 'attach', '-nobrowse', '-owners', 'off', IMAGE], check=True, timeout=90)
    after = observe()
    require(all(before[key] == after[key] for key in ('uuid', 'imageDevice', 'imageInode', 'witnesses')),
            'Unexpected input-proof identity or contents after remount')
    print(json.dumps(dict(after=after, releasedBytes=before['allocatedBytes'] - after['allocatedBytes'])),
          flush=True)


if __name__ == '__main__':
    main()

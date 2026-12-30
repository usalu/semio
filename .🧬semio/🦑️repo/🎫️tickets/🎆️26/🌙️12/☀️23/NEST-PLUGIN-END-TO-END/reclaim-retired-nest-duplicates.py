"""Reclaim reproducible files from the retired local Nest overlay."""
from argparse import ArgumentParser
import os
from pathlib import Path
import shutil
import stat
import subprocess

parser = ArgumentParser()
parser.add_argument("--apply", action="store_true")
args = parser.parse_args()
live = Path("/Users/ueli/Documents/semio")
retired = Path("/Users/ueli/.rb/nest")
manifest = retired / ".playground-copy.json"
if retired.resolve() != retired or live.resolve() != live or not manifest.is_file() or (retired / ".git").exists():
    raise SystemExit("Expected the retired Nest overlay and original workspace")
active = subprocess.run(["lsof", "-a", "-d", "cwd", "-Fn"], capture_output=True, text=True)
if active.returncode != 0:
    raise SystemExit("Unable to verify that the retired overlay is idle")
for line in active.stdout.splitlines():
    if line.startswith("n") and Path(line[1:]).is_relative_to(retired):
        raise SystemExit("A process is using the retired Nest overlay")

def observation(metadata):
    return (metadata.st_dev, metadata.st_ino, metadata.st_size, metadata.st_mtime_ns,
            metadata.st_ctime_ns, metadata.st_mode, metadata.st_nlink)


before = shutil.disk_usage(retired).free
count = 0
logical = 0
for subtree in ("🎓️teaching", "✏️s", "🧰️framework"):
    root = retired / subtree
    if root.is_symlink():
        continue
    for parent, directories, names in os.walk(root, followlinks=False):
        directories[:] = [name for name in directories if not (Path(parent) / name).is_symlink()]
        for name in names:
            copy = Path(parent) / name
            original = live / copy.relative_to(retired)
            try:
                old = copy.lstat()
                if not stat.S_ISREG(old.st_mode) or old.st_size < 262144 or old.st_nlink != 1:
                    continue
                new = original.lstat()
                if not stat.S_ISREG(new.st_mode) or old.st_size != new.st_size or not original.resolve().is_relative_to(live):
                    continue
                with copy.open("rb") as retired_file, original.open("rb") as working_file:
                    if any(block != working_file.read(len(block)) for block in iter(lambda: retired_file.read(1024 * 1024), b"")):
                        continue
                if observation(copy.lstat()) != observation(old) or observation(original.lstat()) != observation(new):
                    continue
                if args.apply:
                    copy.unlink()
                count += 1
                logical += old.st_size
            except FileNotFoundError:
                continue
after = shutil.disk_usage(retired).free
print(f"{'Removed' if args.apply else 'Verified'} {count} retired duplicates ({logical} bytes); volume change {after - before} bytes")

"""🧾️ Retain this release's exact catalog proofs for a final rebuild after UI changes."""

import argparse
import os
import re
import shutil
import subprocess
import time
from pathlib import Path


parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("spool", type=Path)
parser.add_argument("proofs", type=Path)
parser.add_argument("command", nargs=argparse.REMAINDER)
args = parser.parse_args()
args.proofs.mkdir(parents=True, exist_ok=True)

def retain():
    for folder in args.spool.glob("staffage-payload-*"):
        for source in folder.glob("*"):
            if not source.is_file() or source.is_symlink() or not re.fullmatch(r"[a-f0-9]{64}", source.name):
                continue
            target = args.proofs / source.name
            if target.exists():
                continue
            try:
                os.link(source, target)
            except FileNotFoundError:
                continue
            except OSError:
                try:
                    shutil.copyfile(source, target)
                except FileNotFoundError:
                    continue


if args.command:
    command = args.command[1:] if args.command[0] == "--" else args.command
    with subprocess.Popen(command) as process:
        try:
            while process.poll() is None:
                retain()
                time.sleep(0.5)
        finally:
            if process.poll() is None:
                process.terminate()
        retain()
        raise SystemExit(process.returncode)

retain()
print(f"Retained {sum(path.is_file() for path in args.proofs.iterdir())} revision-keyed payloads")

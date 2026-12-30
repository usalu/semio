"""🧊️ Applies the two test patches (sweep shards, one rebuild per leaf in the read audit) to the frozen norm tree only.

Run only on the coordinator's go: python3 -I norm-frozen-apply-twinJ.py [--check|--restore]
--check verifies and changes nothing. --restore puts the saved old files back with new time stamps.
"""

import os
import re
import shutil
import subprocess
import sys
import tempfile

TICKET = os.path.dirname(os.path.abspath(__file__))
FROZEN = os.path.expanduser("~/norm-frozen")
BACKUP = os.path.expanduser("~/norm-frozen-backup-twinJ")
PATCHES = [os.path.join(TICKET, name) for name in ("incremental-audit-once.patch", "history-sweep-shards.patch")]


def files():
    names = []
    for patch in PATCHES:
        with open(patch, encoding="utf-8") as text:
            names += [line[len("+++ b/"):] for line in text.read().split("\n") if line.startswith("+++ b/")]
    return names


def users():
    table = subprocess.run(["ps", "-axo", "pid=,command="], capture_output=True, text=True, errors="replace", check=True).stdout
    return [line for line in table.splitlines()
            if "norm-frozen" in line and "norm-frozen-apply" not in line and re.search(r"cargo|rustc|unit-cache|norm-frozen-build", line)
            and not re.match(r"\s*\d+\s+\S*/(?:zsh|bash)\s+-c\s", line)]


def patched(names):
    result = {}
    with tempfile.TemporaryDirectory() as scratch:
        windows = set()
        for name in names:
            with open(os.path.join(FROZEN, name), "rb") as source:
                data = source.read()
            if b"\r\n" in data:
                windows.add(name)
            os.makedirs(os.path.dirname(os.path.join(scratch, name)), exist_ok=True)
            with open(os.path.join(scratch, name), "wb") as target:
                target.write(data.replace(b"\r\n", b"\n"))
        for patch in PATCHES:
            done = subprocess.run(["patch", "-p1", "-f", "-F0", "-i", patch], cwd=scratch, capture_output=True, text=True)
            if done.returncode:
                sys.exit(f"{os.path.basename(patch)} does not apply to the frozen tree:\n{done.stdout}{done.stderr}")
        for name in names:
            with open(os.path.join(scratch, name), "rb") as source:
                data = source.read()
            result[name] = data.replace(b"\n", b"\r\n") if name in windows else data
    return result


def main():
    if not os.path.isfile(os.path.join(FROZEN, ".frozen-at")):
        sys.exit("no frozen tree")
    busy = users()
    if busy:
        sys.exit("the frozen tree is in use by:\n" + "\n".join(line[:200] for line in busy))
    names = files()
    if "--restore" in sys.argv[1:]:
        for name in names:
            shutil.copyfile(os.path.join(BACKUP, name), os.path.join(FROZEN, name))
        print(f"restored {len(names)} files from {BACKUP}")
        return
    contents = patched(names)
    if "--check" in sys.argv[1:]:
        print(f"check passed: frozen tree unused, both patches apply to {len(names)} files")
        return
    if os.path.exists(BACKUP):
        sys.exit(f"backup folder exists, not overwriting: {BACKUP}")
    for name in names:
        os.makedirs(os.path.dirname(os.path.join(BACKUP, name)), exist_ok=True)
        shutil.copy2(os.path.join(FROZEN, name), os.path.join(BACKUP, name))
    for name, data in contents.items():
        with open(os.path.join(FROZEN, name), "wb") as target:
            target.write(data)
    print(f"applied {len(PATCHES)} patches to {len(names)} files, old ones saved in {BACKUP}")


if __name__ == "__main__":
    main()

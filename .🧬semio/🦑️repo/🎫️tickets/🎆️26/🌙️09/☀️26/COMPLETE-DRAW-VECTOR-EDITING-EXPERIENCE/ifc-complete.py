#!/usr/bin/env python3
"""🧩️ `ifc-complete.py apply|back`: puts g1-m15's unpublished half of the IFC catalog refactor into the tree and takes the 72 bridge files out, or undoes exactly that. Every file is hash checked before anything is written."""
import hashlib, json, os, shutil, sys

ROOT = "/Users/ueli/Documents/semio"
STORE = "/Users/ueli/semio-draw-backup-2026-12-23/ifc-m15"


def digest(path):
    if not os.path.isfile(path):
        return None
    with open(path, "rb") as handle:
        return hashlib.sha256(handle.read()).hexdigest()


def main(mode):
    with open(f"{STORE}/plan.json", encoding="utf8") as handle:
        plan = json.load(handle)
    put, remove = plan["put"], plan["remove"]
    backup = f"{STORE}/backup"
    if mode == "apply":
        wrong = [p for p, row in put.items() if digest(f"{ROOT}/{p}") != row["from"] or digest(f"{STORE}/files/{p}") != row["to"]]
        wrong += [p for p, sha in remove.items() if digest(f"{ROOT}/{p}") != sha]
    else:
        wrong = [p for p, row in put.items() if digest(f"{ROOT}/{p}") != row["to"] or digest(f"{backup}/{p}") != row["from"]]
        wrong += [p for p, sha in remove.items() if digest(f"{ROOT}/{p}") is not None or digest(f"{backup}/{p}") != sha]
    if wrong:
        for path in wrong[:10]:
            print("unexpected content, nothing written:", path)
        return 1
    if mode == "apply":
        for path in [*put, *remove]:
            os.makedirs(os.path.dirname(f"{backup}/{path}"), exist_ok=True)
            shutil.copyfile(f"{ROOT}/{path}", f"{backup}/{path}")
            if digest(f"{backup}/{path}") != digest(f"{ROOT}/{path}"):
                print("backup differs, nothing written:", path)
                return 1
        for path in put:
            shutil.copyfile(f"{STORE}/files/{path}", f"{ROOT}/{path}")
        for path in remove:
            os.remove(f"{ROOT}/{path}")
            folder = os.path.dirname(f"{ROOT}/{path}")
            while folder.startswith(f"{ROOT}/") and not os.listdir(folder):
                os.rmdir(folder)
                folder = os.path.dirname(folder)
    else:
        for path in [*put, *remove]:
            os.makedirs(os.path.dirname(f"{ROOT}/{path}"), exist_ok=True)
            shutil.copyfile(f"{backup}/{path}", f"{ROOT}/{path}")
    print(f"{mode}: {len(put)} files {'taken from g1-m15' if mode == 'apply' else 'restored'}, {len(remove)} files {'removed' if mode == 'apply' else 'restored'}")
    return 0


if __name__ == "__main__":
    if len(sys.argv) != 2 or sys.argv[1] not in ("apply", "back"):
        print(__doc__)
        sys.exit(2)
    sys.exit(main(sys.argv[1]))

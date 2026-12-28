"""🧮️ Reads one compiler volume and counts what a removal of superseded unit folders could free there. Reads only; writes nothing.

Usage: python3 -I bounded.py --memory=1024 --minutes=5 -- python3 -I count-ledger-folders.py <volume>
<volume> is the mount of one compiler volume, the folder that holds `b`, `t` and `u` (for example ~/.l/<id>/x/<child>/m).

Build folders looked at: every folder of the volume, at most five levels deep, that keeps `semio-cargo-provenance`. For each it prints: ledgers, unit files they name, how many of these lie under that folder and exist, unit folders recorded and present, how many are superseded (a later folder of the same scope, crate, target, kinds and features exists), and the GB of those. Only the superseded folders are measured; the volume is never walked."""
import json, os, re, sys

UNIT = re.compile(r"^[0-9a-f]{16}$")
LEDGER = re.compile(r"^cargo-unit-provenance-.*\.json$")
SKIP = {"build", "deps", "incremental", "out", "fingerprint", "registry", "configuration", "tmp", "cargo", ".fseventsd", "semio-cargo-provenance"}


def build_folders(folder, depth):
    try:
        entries = [entry for entry in os.scandir(folder) if entry.is_dir(follow_symlinks=False)]
    except OSError:
        return
    if any(entry.name == "semio-cargo-provenance" for entry in entries):
        yield folder
    if depth:
        for entry in entries:
            if entry.name not in SKIP:
                yield from build_folders(entry.path, depth - 1)


def unit_folder(build, path):
    if not path.startswith(build + os.sep):
        return None
    parts = path[len(build) + 1:].split(os.sep)
    for at in (1, 2):
        if len(parts) > at + 2 and parts[at] == "build" and UNIT.match(parts[at + 2]) and ".." not in parts:
            return os.path.join(build, *parts[:at + 3]), "/".join(parts[:at]), parts[at + 1]
    return None


def size(folder):
    total, stack = 0, [folder]
    while stack:
        try:
            for entry in os.scandir(stack.pop()):
                if entry.is_dir(follow_symlinks=False):
                    stack.append(entry.path)
                else:
                    total += entry.stat(follow_symlinks=False).st_blocks * 512
        except OSError:
            pass
    return total


def count(build):
    ledgers = os.path.join(build, "semio-cargo-provenance")
    names = sorted(name for name in os.listdir(ledgers) if LEDGER.match(name))
    named = under = existing = unreadable = 0
    folders = {}
    for name in names:
        try:
            with open(os.path.join(ledgers, name), encoding="utf-8") as handle:
                ledger = json.load(handle)
            uses = [(path, unit["message"]["package_id"], unit["message"]["target"]["name"], tuple(sorted(unit["message"]["target"]["kind"])), tuple(sorted(unit["message"]["features"])), unit["observedAtMs"]) for unit in ledger["units"] for path in unit["message"]["filenames"]]
            uses += [(script["out_dir"], script["package_id"], "", ("run-custom-build",), (), ledger["builtAtMs"]) for script in ledger["buildScripts"]]
        except (OSError, ValueError, KeyError, TypeError):
            unreadable += 1
            continue
        for path, package, target, kinds, features, at in uses:
            named += 1
            found = unit_folder(build, path)
            if not found:
                continue
            under += 1
            existing += os.path.exists(path)
            folder, scope, crate = found
            identity = (package, target, kinds, features)
            held = folders.get(folder, False)
            if held is False:
                folders[folder] = (identity, (scope, crate, target, kinds, features), at)
            elif held is not None:
                folders[folder] = None if held[0] != identity else (identity, held[1], max(held[2], at))
    present = {folder: row for folder, row in folders.items() if row is not None and os.path.isdir(folder) and not os.path.islink(folder)}
    newest = {}
    for _, key, at in present.values():
        newest[key] = max(at, newest.get(key, at))
    superseded = [folder for folder, (_, key, at) in present.items() if newest[key] > at]
    gigabytes = sum(size(folder) for folder in superseded) / 1e9
    print(f"{build}\n  ledgers {len(names)} (unreadable {unreadable}) | unit files named {named}, under this folder {under}, existing {existing}\n  unit folders recorded {len(folders)}, named as two units {sum(row is None for row in folders.values())}, judged and present {len(present)} | superseded {len(superseded)}, {gigabytes:.2f} GB")
    return len(superseded), gigabytes


def main():
    if len(sys.argv) != 2 or not os.path.isdir(sys.argv[1]):
        sys.exit(__doc__)
    volume = os.path.abspath(sys.argv[1])
    rows = [count(build) for top in ("b", "t", "u") for build in build_folders(os.path.join(volume, top), 4)]
    print(f"TOTAL build folders with ledgers {len(rows)} | superseded unit folders {sum(row[0] for row in rows)} | {sum(row[1] for row in rows):.2f} GB")


main()

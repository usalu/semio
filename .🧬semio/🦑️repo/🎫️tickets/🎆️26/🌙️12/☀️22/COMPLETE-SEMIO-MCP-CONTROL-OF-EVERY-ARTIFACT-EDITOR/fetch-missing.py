#!/usr/bin/env python3
"""🛰️ Brings source files up to the newest head of the replica store without touching the replica, its state or its daemon.

python3 fetch-missing.py [--apply] [--all | PATH...]
  PATH      a file or a directory of the working tree: every head below it
  (none)    every `#[path]`, `include!` and Cargo.toml reference that points to an absent file
  --all     every source file (.rs .toml .ts .json) outside tickets, generated output and the repo product
  --apply   write; without it only list. A replaced file is first copied to 🗑️generated/shared/replaced/."""
import hashlib, json, os, re, shutil, subprocess, sys, tempfile, time

ROOT = "/Users/ueli/Documents/semio"
STORE = "/Volumes/semio-store/v1"
TICKET = os.path.dirname(os.path.abspath(__file__))
SHARED = f"{TICKET}/🗑️generated/shared"
BUN = f"/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun"
REPLICA = f"{ROOT}/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts"
US = "g1-m14"
SOURCE = (".rs", ".toml", ".ts", ".json")
sha = lambda data: hashlib.sha256(data).hexdigest()


def read(path):
    try:
        with open(path, "rb") as file:
            return file.read()
    except (FileNotFoundError, NotADirectoryError, IsADirectoryError):
        return None


def blob(digest):
    """📦️ The bytes of a stored content, only when they hash to their name."""
    data = read(f"{STORE}/blobs/{digest[:2]}/{digest}") if digest else None
    return data if data is not None and sha(data) == digest else None


def wanted(path):
    parts = path.split("/")
    return (path.endswith(SOURCE) and parts[0] not in (".🧬semio", ".git", ".cache", "units") and "🛍️products/🦑️repo/" not in path
            and not path.endswith("Cargo.lock") and not any(p in ("target", "node_modules", "dist") or "generated" in p for p in parts))


def materialised():
    """🗂️ What the replica recorded as present here, read from a copy of its state."""
    with tempfile.TemporaryDirectory() as directory:
        os.makedirs(f"{directory}/.cache/f")
        for name in ("state.ckp", "state.ckp.prev", "state.wal", "state.wal.prev", "machine.json"):
            if os.path.exists(f"{ROOT}/.cache/f/{name}"):
                shutil.copyfile(f"{ROOT}/.cache/f/{name}", f"{directory}/.cache/f/{name}")
        script = f"{directory}/dump.ts"
        with open(script, "w", encoding="utf-8") as file:
            file.write(f"""const m=await import({json.dumps(REPLICA)});const t=m.tablesV1();await m.loadLocal(m.localPathsV1(process.argv[2]),t,"read");
const out:Record<string,string>={{}};for(let id=0;id<t.book.count;id++){{const path=t.book.name(id),row=t.files.get(path);if(row?.sha256)out[path]=row.sha256;}}
await Bun.write(process.argv[3],JSON.stringify(out));""")
        subprocess.run([BUN, script, directory, f"{directory}/files.json"], check=True, capture_output=True)
        with open(f"{directory}/files.json", encoding="utf-8") as file:
            return json.load(file)


def held_puts():
    held = set()
    with open(f"{ROOT}/.cache/f/held-stale.jsonl", encoding="utf-8", errors="replace") as file:
        for line in file:
            try:
                row = json.loads(line)
                held.add((row["path"], row.get("sha256"), row.get("hlc")))
            except (ValueError, KeyError):
                continue
    return held


def histories(select):
    """📜️ path → every version the newest snapshot and the journals of all origins know, oldest first."""
    found = {}

    def note(path, event):
        if select(path):
            found.setdefault(path, {})[event["hlc"]] = (event["hlc"], event.get("operation"), event.get("sha256"), event.get("base"))

    snapshots = [(name, f"{STORE}/snapshots/{origin}/{name}") for origin in os.listdir(f"{STORE}/snapshots") if os.path.isdir(f"{STORE}/snapshots/{origin}")
                 for name in os.listdir(f"{STORE}/snapshots/{origin}") if name.endswith(".json")]
    with open(max(snapshots)[1], encoding="utf-8") as file:
        manifest = json.load(file)["manifest"]
    for path, event in manifest.items():
        note(path, event)
    del manifest
    for origin in os.listdir(f"{STORE}/origins"):
        directory = f"{STORE}/origins/{origin}/segments"
        for name in sorted(os.listdir(directory)) if os.path.isdir(directory) else ():
            if not name.endswith(".jsonl"):
                continue
            with open(f"{directory}/{name}", encoding="utf-8", errors="replace") as file:
                for line in file:
                    try:
                        event = json.loads(line)
                        note(event["path"], event)
                    except (ValueError, KeyError):
                        continue
    return {path: [versions[hlc] for hlc in sorted(versions)] for path, versions in found.items()}


def head_of(path, versions, held):
    """🥇️ The newest version that is not a republished older content (the replica's `stale-put-held`)."""
    index = len(versions) - 1
    while index >= 0:
        hlc, operation, digest, base = versions[index]
        earlier = [v[2] for v in versions[:index]]
        stale = operation == "put" and earlier and digest != earlier[-1] and digest in earlier[:-1] and base != earlier[-1]
        if not stale and (path, digest, hlc) not in held:
            return versions[index]
        index -= 1
    return None


def committed():
    """🧾️ path → git object name of the last commit."""
    listing = subprocess.run(["git", "-C", ROOT, "ls-tree", "-r", "-z", "HEAD"], capture_output=True, check=True).stdout.decode("utf-8", "replace")
    return {entry.split("\t", 1)[1]: entry.split()[2] for entry in listing.split("\0") if entry}


def listed_edits():
    paths = set()
    for name, parse in ((f"{ROOT}/.cache/f/unpublished-edits.jsonl", lambda line: json.loads(line)["path"]), (f"{TICKET}/kept-files.txt", str.strip)):
        if os.path.exists(name):
            with open(name, encoding="utf-8", errors="replace") as file:
                for line in file:
                    try:
                        paths.add(parse(line).replace(f"{ROOT}/", ""))
                    except (ValueError, KeyError):
                        continue
    return paths


def merger():
    """🔀️ `merged()` of keep-edits.py, without starting its watch loop."""
    with open(f"{TICKET}/keep-edits.py", encoding="utf-8") as file:
        source = file.read().split("\nwhile True:")[0]
    space = {}
    argv, sys.argv = sys.argv, ["keep-edits.py"]
    exec(compile(source, "keep-edits.py", "exec"), space)
    sys.argv = argv

    def merge(path, theirs, ours, base):
        space["bases"] = lambda *_: [base]
        return space["merged"](path, theirs, ours)

    return merge


def references():
    """🔗️ Absent files and crate directories that a source file or a manifest of the tree points to."""
    listing = subprocess.run(["git", "-C", ROOT, "ls-files", "-z", "-co", "--exclude-standard", "*.rs", "*Cargo.toml"], capture_output=True, check=True)
    absent = {}
    for path in listing.stdout.decode("utf-8", "replace").split("\0"):
        data = read(f"{ROOT}/{path}") if path else None
        if data is None:
            continue
        text = data.decode("utf-8", "replace")
        manifest = path.endswith("Cargo.toml")
        pattern = r'\bpath\s*=\s*"([^"]+)"' if manifest else r'(?:^\s*#\[path\s*=\s*|\binclude(?:_str|_bytes)?!\(\s*)"([^"]+)"'
        for target in re.findall(pattern, text, re.M):
            full = os.path.normpath(os.path.join(os.path.dirname(path), target))
            if not full.startswith("..") and not os.path.exists(f"{ROOT}/{full}"):
                absent.setdefault(full, path)
    return absent


def main():
    apply = "--apply" in sys.argv
    every = "--all" in sys.argv
    given = [os.path.relpath(os.path.join(ROOT, a), ROOT) for a in sys.argv[1:] if not a.startswith("--")]
    refs = {} if given or every else references()
    targets = given or list(refs)
    under = lambda path: any(path == t or path.startswith(f"{t}/") for t in targets)
    index = histories(wanted if every else under)
    held, here, git, edits, merge = held_puts(), materialised(), committed(), listed_edits(), merger()
    rows = []
    for path, versions in sorted(index.items()):
        head = head_of(path, versions, held)
        if head is None:
            continue
        hlc, operation, digest, _ = head
        origin = hlc.split("-", 2)[2]
        local = read(f"{ROOT}/{path}")
        mine = None if local is None else sha(local)
        if operation != "put":
            if local is not None and operation == "delete":
                rows.append(("deleted-head", path, "-", origin))
            continue
        if mine == digest:
            continue
        data = blob(digest)
        if local is None:
            if os.path.lexists(f"{ROOT}/{path}"):
                continue
            state = "no-blob" if data is None else "absent-but-ours" if path in edits or here.get(path) == digest else "new"
        else:
            known = [v[2] for v in versions]
            header = f"blob {len(local)}\0".encode()
            old = mine in known or git.get(path) == hashlib.sha1(header + local).hexdigest()
            published_by_us = any(v[2] == mine and v[0].endswith(f"-{US}") for v in versions)
            descends = any(v[3] == mine for v in versions)
            if here.get(path) == digest and not old:
                continue
            if old and not (published_by_us and not descends):
                state = "outdated"
            elif not old and path not in edits and blob(mine) is not None and not published_by_us:
                state = "outdated"
            else:
                state = "ours+newer"
            if data is None:
                state = "no-blob"
        if state == "ours+newer":
            start = blob(here.get(path)) if here.get(path) not in (None, mine, digest) else None
            if start is None:
                lines = set(local.split(b"\n"))
                candidates = [b for b in (blob(v[2]) for v in versions if v[2] not in (mine, digest)) if b is not None]
                if path in git:
                    candidates.append(subprocess.run(["git", "-C", ROOT, "cat-file", "blob", git[path]], capture_output=True).stdout)
                start = min(candidates, key=lambda b: len(lines ^ set(b.split(b"\n"))), default=None)
            both = None if start is None else merge(path, data, local, start)
            state = "unmerged" if both is None else "has-head" if both == local else "merged"
            data = both
        if apply and state in ("new", "outdated", "merged"):
            target = f"{ROOT}/{path}"
            if read(target) != local:
                state = "changed-meanwhile"
            else:
                if local is None:
                    os.makedirs(os.path.dirname(target), exist_ok=True)
                    with open(target, "xb") as file:
                        file.write(data)
                else:
                    keep = f"{SHARED}/replaced/{mine[:12]}-{sha(path.encode())[:12]}{os.path.splitext(path)[1]}"
                    os.makedirs(os.path.dirname(keep), exist_ok=True)
                    shutil.copyfile(target, keep)
                    with open(target, "wb") as file:
                        file.write(data)
        rows.append((state, path, digest, origin))
    for path, source in sorted(refs.items()):
        if not any(known == path or known.startswith(f"{path}/") for known in index):
            rows.append(("unpublished", path, "-", f"referenced by {source}"))
    os.makedirs(SHARED, exist_ok=True)
    report = f"{SHARED}/fetch-{'apply' if apply else 'list'}-{int(time.time())}.tsv"
    with open(report, "w", encoding="utf-8") as file:
        file.writelines("\t".join(row) + "\n" for row in rows)
    counts = {}
    for row in rows:
        counts[row[0]] = counts.get(row[0], 0) + 1
    print(json.dumps(counts, sort_keys=True), report, sep="\n")


if __name__ == "__main__":
    main()

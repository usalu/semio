"""🛟️ Second net for the stage overlays that a clean-up may take: looks through every overlay except the 3 newest, oldest first, and clones each file that differs both from its stage and from live into a folder of its own as soon as it is found, with one row per copy. Reads the overlays only; never moves, follows no link.
usage: nice -n 10 python3 -I overlay-hand-edits.py <reading file naming the overlays> [--full]   then   ... --classify
Without --full only files whose change time is later than the last refresh of their overlay are looked at. --classify fills in whether the bytes of every copy are known elsewhere."""
import collections, concurrent.futures, ctypes, datetime, filecmp, hashlib, json, os, re, shutil, subprocess, sys

HOME = os.path.expanduser("~")
LIVE = HOME + "/Documents/semio"
BASE = HOME + "/.l/3f08"
STAGES = HOME + "/.local/share/semio"
OUT = STAGES + "/overlay-hand-edits-2026-12-29"
FULL = "--full" in sys.argv
FOUND = OUT + ("/found-full.jsonl" if FULL else "/found-after-refresh.jsonl")
LEFT_DIRECTORIES = {"node_modules", "target", ".git", ".cache", "⚡️cache", "🗑️generated"}
LEFT_FILES = {".land-overlay", ".repo-stage-native", ".DS_Store"}
COPY_LIMIT, FREE_FLOOR = 2 * 10**9, 30 * 2**30
SYSTEM = ctypes.CDLL("libSystem.B.dylib", use_errno=True)


def say(*words):
    print(datetime.datetime.now().strftime("%H:%M:%S"), *words, flush=True)


def digest(path, kind):
    hashed = hashlib.new(kind)
    if kind == "sha1":
        hashed.update(b"blob %d\0" % os.lstat(path).st_size)
    with open(path, "rb") as handle:
        for block in iter(lambda: handle.read(1 << 20), b""):
            hashed.update(block)
    return hashed.hexdigest()


def stage_folders():
    found = {}
    for name in os.listdir(STAGES):
        first = os.path.join(STAGES, name)
        if not os.path.isdir(first) or first == OUT:
            continue
        for path in [first] + [os.path.join(first, child) for child in os.listdir(first) if os.path.isdir(os.path.join(first, child))]:
            found[hashlib.sha256(os.path.realpath(path).encode()).hexdigest()[:6]] = os.path.realpath(path)
    return found


def refreshed(overlay):
    try:
        return json.load(open(overlay + ".sync.json"))
    except (OSError, ValueError):
        try:
            return {"at": os.lstat(overlay + "/.land-overlay").st_mtime * 1000, "staged": []}
        except OSError:
            return {"at": None, "staged": []}


def files_of(root, at, gaps, left):
    """Relative paths of the regular files of a tree; without --full only those changed after the last refresh, listed by find."""
    if not FULL and at is not None:
        prune = []
        for name in sorted(LEFT_DIRECTORIES):
            prune += ["-name", name, "-o"]
        since = datetime.datetime.fromtimestamp(at / 1000 + 2).strftime("%Y-%m-%d %H:%M:%S")
        child = subprocess.Popen(["/usr/bin/find", root, "-type", "d", "("] + prune[:-1] + [")", "-prune", "-o", "-type", "f", "-newerct", since, "-print0"], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
        rest = b""
        for block in iter(lambda: child.stdout.read1(1 << 16), b""):
            *ready, rest = (rest + block).split(b"\0")
            for raw in ready:
                path = os.fsdecode(raw)
                if os.path.basename(path) not in LEFT_FILES:
                    yield os.path.relpath(path, root)
        if child.wait():
            gaps.append((root, "find ended with %d" % child.returncode))
        return
    stack = [""]
    while stack:
        folder = stack.pop()
        try:
            members = list(os.scandir(os.path.join(root, folder)))
        except OSError as error:
            gaps.append((os.path.join(root, folder), str(error)))
            continue
        for member in members:
            relative = folder + "/" + member.name if folder else member.name
            if member.is_symlink():
                left["symbolic link"] += 1
            elif member.is_dir(follow_symlinks=False):
                if member.name in LEFT_DIRECTORIES:
                    left["folder " + member.name] += 1
                else:
                    stack.append(relative)
            elif member.is_file(follow_symlinks=False) and member.name not in LEFT_FILES:
                yield relative


def clone(source, target):
    os.makedirs(os.path.dirname(target), exist_ok=True)
    if os.path.lexists(target):
        os.remove(target)
    if SYSTEM.clonefile(os.fsencode(source), os.fsencode(target), 1) != 0:
        shutil.copy2(source, target, follow_symlinks=False)


def one(job):
    name, stage = job
    overlay = os.path.join(BASE, name)
    record = refreshed(overlay)
    at, laid = record.get("at"), set(record.get("staged") or [])
    gaps, left, seen, copied, size = [], collections.Counter(), 0, 0, 0
    if not os.path.isdir(overlay):
        return name, stage, "MISSING", 0, 0, gaps, left
    with open(FOUND, "a") as found:
        for root, aside in ((overlay, ""), (overlay + ".real", ".real")):
            if not os.path.isdir(root) or os.path.islink(root):
                continue
            for relative in files_of(root, at, gaps, left):
                seen += 1
                path, live = os.path.join(root, relative), os.path.join(LIVE, relative)
                try:
                    mine = os.lstat(path)
                    try:
                        theirs = os.lstat(live)
                    except (FileNotFoundError, NotADirectoryError):
                        theirs = None
                    if theirs is not None and theirs.st_size == mine.st_size:
                        if at is not None and abs(theirs.st_mtime - mine.st_mtime) < 0.002 and mine.st_ctime * 1000 <= at + 2000:
                            continue
                        if filecmp.cmp(path, live, shallow=False):
                            continue
                    staged = os.path.join(stage, "tree", relative) if stage else None
                    if staged and os.path.isfile(staged) and filecmp.cmp(path, staged, shallow=False):
                        left["equal to its stage"] += 1
                        continue
                    if size > COPY_LIMIT // 4 or shutil.disk_usage(HOME).free < FREE_FLOOR:
                        gaps.append((path, "not copied: size or free space limit"))
                        continue
                    target = os.path.join(OUT, name + aside, relative)
                    clone(path, target)
                    sha = digest(path, "sha256")
                    row = {"overlay": name + aside, "path": relative, "sha256": sha, "sha1": digest(path, "sha1"), "size": mine.st_size, "mtime": mine.st_mtime, "stage": os.path.basename(stage) if stage else "no stage", "live": "absent" if theirs is None else "other", "after": at is not None and mine.st_ctime * 1000 > at + 2000, "laid": relative in laid, "copy": "ok" if digest(target, "sha256") == sha else "DIFFERS"}
                    found.write(json.dumps(row, ensure_ascii=False) + "\n")
                    found.flush()
                    copied += 1
                    size += mine.st_size
                except OSError as error:
                    gaps.append((path, str(error)))
    return name, stage, seen, copied, size, gaps, left


def classify():
    rows = [json.loads(line) for source in (OUT + "/found-after-refresh.jsonl", OUT + "/found-full.jsonl") if os.path.exists(source) for line in open(source)]
    rows = list({(row["overlay"], row["path"]): row for row in rows}.values())
    asked = subprocess.run(["git", "cat-file", "--batch-check"], cwd=LIVE, input="".join(row["sha1"] + "\n" for row in rows), capture_output=True, text=True, check=True).stdout.split("\n")
    held = {line.split(" ")[0] for line in asked if line.split(" ")[1:2] == ["blob"]}
    say(len(rows), "copies,", len(held), "distinct ones are git objects")
    wanted = {row["size"] for row in rows if row["sha1"] not in held}
    known, unread = {}, []
    stores = [os.path.join(STAGES, name, part) for name in os.listdir(STAGES) for part in ("base", "tree") if os.path.join(STAGES, name) != OUT]
    stores += [os.path.join(STAGES, name) for name in os.listdir(STAGES) if "-rollback-" in name] + [HOME + "/.l/.r"]
    for store in stores:
        for folder, directories, names in os.walk(store):
            directories[:] = [entry for entry in directories if entry not in LEFT_DIRECTORIES]
            for entry in names:
                path = os.path.join(folder, entry)
                try:
                    if not os.path.islink(path) and os.lstat(path).st_size in wanted:
                        known.setdefault(digest(path, "sha256"), path[len(HOME) + 1:])
                except OSError as error:
                    unread.append((path, str(error)))
    shared = collections.defaultdict(set)
    for row in rows:
        shared[(row["path"], row["sha256"])].add(row["overlay"])
    for row in rows:
        row["elsewhere"] = "git object" if row["sha1"] in held else known.get(row["sha256"], "")
    stamp = lambda value: datetime.datetime.fromtimestamp(value).strftime("%m-%d %H:%M:%S")
    with open(OUT + "/index.tsv", "w") as index:
        index.write("overlay\tpath\tsha256\tchanged\tsize\tstage\tfound-nowhere-else\tknown-elsewhere\ton-live\tchanged-after-refresh\tlaid-from-a-stage\toverlays-with-these-bytes\tcopy\n")
        for row in sorted(rows, key=lambda row: (bool(row["elsewhere"]), row["overlay"], row["path"])):
            index.write("\t".join(str(cell) for cell in (row["overlay"], row["path"], row["sha256"], stamp(row["mtime"]), row["size"], row["stage"], "" if row["elsewhere"] else "YES", row["elsewhere"], row["live"], row["after"], row["laid"], len(shared[(row["path"], row["sha256"])]), row["copy"])) + "\n")
    alone = [row for row in rows if not row["elsewhere"]]
    say("copied", len(rows), "| found nowhere else", len(alone), "| bad copies", sum(row["copy"] != "ok" for row in rows), "| stores not read", len(unread))
    groups = collections.defaultdict(list)
    for row in alone:
        groups[(row["overlay"], row["stage"])].append(row)
    for (overlay, stage), group in sorted(groups.items()):
        kinds = collections.Counter(os.path.splitext(row["path"])[1] for row in group)
        say("nowhere else", overlay, stage, len(group), "files, last change", stamp(max(row["mtime"] for row in group)), dict(kinds.most_common(4)))


def main():
    if "--classify" in sys.argv:
        return classify()
    names = re.findall(r"^\s+(st-\S+) ", open(sys.argv[1]).read(), re.M)
    wanted = list(reversed(names[3:]))
    os.makedirs(OUT, exist_ok=True)
    stages = stage_folders()
    say(len(wanted), "overlays, oldest first,", "all files" if FULL else "files changed after the last refresh")
    with concurrent.futures.ThreadPoolExecutor(4) as pool:
        for index, done in enumerate(pool.map(one, [(name, stages.get(name[-6:])) for name in wanted])):
            name, stage, seen, copied, size, gaps, left = done
            say(f"{index + 1}/{len(wanted)} {name}: looked at {seen}, copied {copied} ({size} bytes), stage {os.path.basename(stage) if stage else 'none'}; not read {len(gaps)}; left out {dict(left)}")
            with open(OUT + "/not-read.txt", "a") as out:
                out.writelines(f"{path}: {why}\n" for path, why in gaps)


main()

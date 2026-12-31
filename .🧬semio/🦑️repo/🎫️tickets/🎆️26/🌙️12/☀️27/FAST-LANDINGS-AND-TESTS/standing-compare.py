#!/usr/bin/env python3
"""⚖️ standing-compare.py <stage name> [--again (only a standing run)]: lays the copy of would-promote.py the old way and the standing way (copy only, no capture), compares them entry by entry, each difference held against live."""
import contextlib, filecmp, os, shutil, stat, sys, tempfile, time, types
HERE = os.path.dirname(os.path.abspath(__file__)); FIT = os.path.join(os.path.dirname(HERE), "FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS")
sys.dont_write_bytecode = True

def load(path, name):
    module = types.ModuleType(name); module.__file__ = path
    text = open(path, encoding="utf8").read().split("\ntry:\n    main()")[0]
    exec(compile(text, path, "exec"), module.__dict__)
    return module

def said(*words):
    print(time.strftime("%H:%M:%S"), *words, flush=True)

def plan(tool, folder, work):
    tree = work + "/t/"; os.makedirs(tree)
    mine, deletes = tool.merged([folder], tree)
    listed, walked, listings = tool.manifests()
    touched, reachable = tool.reached(tree, mine, deletes, listed, listings)
    L, SKIP = tool.L, tool.SKIP
    below = {os.path.relpath(a, L) + "/." for f in listings if f and os.path.isdir(L + f) for a, names, _ in os.walk(L + f) if not set(os.path.relpath(a, L).split("/")) & (SKIP | {"node_modules", "target"})}
    return tree, deletes, mine, {p for files in listed.values() for p in files} | {p for p in reachable if os.path.isfile((tree if p in mine else L) + p)}, walked | {f[:-2] for f in below}

@contextlib.contextmanager
def timed(laying, told):
    asked = time.monotonic()
    with laying() as lay:
        told["lock"] = time.monotonic() - asked
        yield lay
        told["waited"], told["entries"] = lay.waited, lay.count

def rows(root):
    found = {}
    for base, names, files in os.walk(root):
        for name in names + files:
            path = os.path.join(base, name); row = os.lstat(path)
            what = os.readlink(path).replace(root, "OUT") if stat.S_ISLNK(row.st_mode) else row.st_size if stat.S_ISREG(row.st_mode) else None
            found[os.path.relpath(path, root)] = (stat.S_IFMT(row.st_mode), stat.S_IMODE(row.st_mode), what)
    return found

def compare(old, new, since, live):
    a, b = rows(old), rows(new)
    differ = [(rel, a.get(rel), b.get(rel)) for rel in sorted(set(a) | set(b)) if a.get(rel) != b.get(rel)]
    for rel, row in a.items():
        if row[0] == stat.S_IFREG and b.get(rel) == row and not filecmp.cmp(os.path.join(old, rel), os.path.join(new, rel), shallow=False): differ.append((rel, "text of old", "text of new differs"))
    kinds = {k: sum(1 for r in a.values() if r[0] == k) for k in (stat.S_IFREG, stat.S_IFLNK, stat.S_IFDIR)}
    said(f"compared {len(a)} old and {len(b)} new entries ({kinds[stat.S_IFREG]} files, {kinds[stat.S_IFLNK]} links, {kinds[stat.S_IFDIR]} folders): {len(differ)} differences")
    for rel, x, y in differ:
        try: row = os.lstat(live + rel); moved = "live changed since the start" if max(row.st_mtime, row.st_ctime) >= since else "live unchanged since the start"
        except OSError: moved = "not on live"
        try:
            a_, b_ = live + rel, os.path.join(new, rel)
            if os.path.islink(b_): equal = os.readlink(b_) == a_ or os.path.islink(a_) and os.readlink(a_) == os.readlink(b_)
            elif os.path.isdir(b_): equal = os.path.isdir(a_)
            else: equal = filecmp.cmp(a_, b_, shallow=False)
        except OSError: equal = False
        said("DIFFERS", rel, "old", x, "new", y, "|", moved, "| new is as live is now" if equal else "| NEW IS NOT AS LIVE IS NOW")

def standing(tool, folder, lock):
    work = tempfile.mkdtemp(prefix="wpcmp", dir="/private/tmp"); told = {}; started = time.monotonic()
    try:
        ready = plan(tool, folder, work); planned = time.monotonic()
        mirror, how = tool.copied(work, tool.STANDING, lock, lambda: timed(tool.gentle.laying, told), *ready)
        said(f"standing run: plan {planned - started:.0f} s, copy {time.monotonic() - planned:.0f} s (until the copy lock {told.get('lock', 0):.0f} s, gentle rests for quiet or beat {told.get('waited', 0):.0f} s), together {time.monotonic() - started:.0f} s; {how}; load {os.getloadavg()[0]:.0f}")
        return mirror
    finally: tool.discard(work)

def again(new, folder):
    lock = new.taken(new.STANDING)
    if lock is None: sys.exit("the standing copy is held by another run")
    try: standing(new, folder, lock)
    finally: new.sweep(new.STANDING); os.close(lock)
    said("done")

def main():
    free = shutil.disk_usage("/System/Volumes/Data").free
    if free < 40000 << 20: sys.exit(f"only {free >> 20} MB free")
    if sys.argv[2:] == ["--again"]: return again(load(HERE + "/would-promote.standing-candidate.py", "standing_candidate"), os.path.expanduser("~/.local/share/semio/" + sys.argv[1]))
    folder = os.path.expanduser("~/.local/share/semio/" + sys.argv[1])
    old = load(FIT + "/would-promote.py", "old")
    new = load(HERE + "/would-promote.standing-candidate.py", "standing_candidate")
    lock = new.taken(new.STANDING)
    if lock is None: sys.exit("the standing copy is held by another run")
    work = tempfile.mkdtemp(prefix="wpcmp", dir="/private/tmp"); told = {}; since = time.time(); started = time.monotonic()
    try:
        ready = plan(old, folder, work); planned = time.monotonic()
        with timed(old.gentle.laying, told) as lay: old.build(lay, work + "/m", *ready)
        old.silence(work + "/m", ready[2])
        said(f"old way: plan {planned - started:.0f} s, copy {time.monotonic() - planned:.0f} s (until the copy lock {told['lock']:.0f} s, gentle rests {told['waited']:.0f} s), {told['entries']} entries counted by gentle-copy, load {os.getloadavg()[0]:.0f}")
        mirror = standing(new, folder, lock)
        compare(work + "/m", mirror, since, old.L)
    finally:
        old.discard(work); new.sweep(new.STANDING); os.close(lock)
    said("done")

main()

"""🧷️ Are the edits of every applied list still in the tree, or replaced by a later list of ours? A sync or a hand can drop them without a word.

Run: python3 -I -B check-applied.py [--root <folder>] [--recent 20] [--all]   (before the trial snapshot and before a cut; exit 1 while an edit is LOST)
LOST: the text of before the edit is there and none of the added lines. REWRITTEN: neither old nor new text is there (shown for the last --recent lists, all with --all): read it.
The applied lists are those of `🧾️edits/applied.json`, in the order they were applied.
"""
import glob, importlib.util, json, os, sys, unicodedata

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("apply", os.path.join(HERE, "apply-after-picture.py"))
apply = importlib.util.module_from_spec(spec)
spec.loader.exec_module(apply)


def lines(text):
    return {line.strip() for line in text.split("\n") if len(line.strip()) >= 40}


def set_aside(root):
    """The copies the sync set aside, by path: a dropped edit that one of them still holds was dropped by a sync."""
    copies = {}
    for record in glob.glob(os.path.join(glob.escape(root), ".cache", "f", "lost", "*", ".lost.json")):
        with open(record, encoding="utf-8") as handle:
            held = json.load(handle)
        copy = os.path.join(os.path.dirname(record), held["name"])
        if os.path.isfile(copy):
            with open(copy, "rb") as handle:
                copies.setdefault(unicodedata.normalize("NFC", held["path"]), []).append(unicodedata.normalize("NFC", handle.read().decode("utf-8", "replace")))
    return copies


def main():
    root = os.path.abspath(sys.argv[sys.argv.index("--root") + 1] if "--root" in sys.argv else os.path.join(HERE, *[".."] * 7))
    recent = int(sys.argv[sys.argv.index("--recent") + 1]) if "--recent" in sys.argv else 20
    module = apply.plans(root)
    with open(os.path.join(HERE, "🧾️edits", "applied.json"), encoding="utf-8") as handle:
        names = json.load(handle)
    edits, moves, unread = [], [], []
    for name in names:
        try:
            moved, made, _, _, _ = apply.entries(module, name)
        except (OSError, ValueError, KeyError, SystemExit) as error:
            unread.append((name, str(error)))
            continue
        moves += [(len(edits), source, target) for source, target in moved]
        edits += [(name, rel, find, replace, label) for rel, find, replace, label, _ in made]

    def place(rel, since):
        for at, source, target in moves:
            if at >= since and (rel == source or rel.startswith(source.rstrip("/") + "/")):
                rel = target + rel[len(source):]
        return rel

    copies = set_aside(root)
    texts, missing, evolved, replaced, held = {}, [], [], 0, 0
    for index, (name, rel, find, replace, label) in enumerate(edits):
        where = place(rel, index)
        if where not in texts:
            data = apply.read(root, where)
            texts[where] = None if data is None else unicodedata.normalize("NFC", data.decode("utf-8", "replace"))
        now, find, replace = texts[where], unicodedata.normalize("NFC", find), unicodedata.normalize("NFC", replace)
        if now is not None and (find not in now if replace in find else replace in now):
            held += 1
            continue
        later = [other for at, (other, r, f, p, _) in enumerate(edits) if at > index and place(r, at) == where and (f in replace or replace in f or lines(f) & lines(replace))]
        if later:
            replaced += 1
            continue
        added = lines(replace) - lines(find)
        there = set() if now is None else {line for line in added if line in now}
        if added and there == added and replace not in find:
            held += 1
        elif now is not None and added and not there and find in now and replace not in find:
            synced = any(all(line in copy for line in added) for copy in copies.get(unicodedata.normalize("NFC", where), []))
            missing.append((name, label, where, ("a set-aside copy still has it (dropped by a sync): " if synced else "the old text is there, this is not: ") + sorted(added)[0][:150]))
        else:
            evolved.append((name, label, where, "the file is gone" if now is None else (sorted(added - there) or [replace.strip().split("\n")[0]])[0][:160]))
    print(f"{len(names)} applied lists, {len(edits)} edits: {held} in the tree, {replaced} replaced by a later list, {len(missing)} LOST (old text there, new not), {len(evolved)} rewritten since")
    for kind, rows in (("LOST", missing), ("REWRITTEN", evolved if "--all" in sys.argv else [row for row in evolved if row[0] in names[-recent:]])):
        for name, label, where, what in rows:
            print(f"  {kind} {name} {label}\n    {where}\n    {what}")
    for name, error in unread:
        print(f"  UNREAD {name}: {error}")
    return 1 if missing or unread else 0


sys.exit(main())

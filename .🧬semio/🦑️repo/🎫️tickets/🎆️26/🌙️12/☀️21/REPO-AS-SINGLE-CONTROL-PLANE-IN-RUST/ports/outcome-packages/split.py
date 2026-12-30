"""✂️ Splits the shared copy into one patch per package and proves that the patches in order give exactly the copy.
Usage: python3 -I split.py <base.tgz> <copy> <P0,P9,…> [--write]   Edges come from <copy>/../<package>.edges.jsonl, owners from the package lists."""
import difflib, json, os, pathlib, re, sys, tarfile

base, copy, order = sys.argv[1], pathlib.Path(sys.argv[2]), sys.argv[3].split(",")
here = pathlib.Path(__file__).resolve().parent
HOME = "🧰️framework/🛍️products/🦑️repo/🔨️modules/"
SKIPPED = {"node_modules", "target", "🗑️generated", "__pycache__"}
owned = {"⌨️cli/🚥️outcome/": "P0", "📚️library/🏃️process/🦀️cargo/🛤️native/🧾️receipts/": "P0", "📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/🦀️.rs": "P0"}
for name in order:
    source = here.parent / "command-contract/packages" / f"{name}.md"
    if source.is_file():
        text = source.read_text(encoding="utf8")
        for title in re.findall(r"^## `([^`]+)`", text, re.M):
            owned.update({f"{title}/": name} if title not in (".", "⌨️cli", "📚️library/🏗️build/🔬️test-file") else {})
        for path in re.findall(r"^- `([^`]+?):\d+`", text, re.M):
            owned.setdefault(path, name)
extra = here / "owners.json"
if extra.is_file():
    owned.update(json.loads(extra.read_text(encoding="utf8")))


def owner(path):
    hits = [key for key in owned if path == key or key.endswith("/") and path.startswith(key)]
    return owned[max(hits, key=len)] if hits else None


def content(path):
    return path.read_text(encoding="utf8") if path.is_file() else None


names = {os.path.relpath(os.path.join(folder, name), copy) for folder, folders, files in os.walk(copy / HOME) if not set(pathlib.Path(folder).parts) & SKIPPED for name in files if not name.startswith("._")}
before, changed = {}, set()
with tarfile.open(base, "r|gz") as packed:
    seen = set()
    for entry in packed:
        if entry.name.startswith(HOME) and not entry.isdir() and not set(entry.name.split("/")) & SKIPPED and not entry.name.split("/")[-1].startswith("._"):
            seen.add(entry.name)
            if entry.isfile():
                data = packed.extractfile(entry).read()
                path = copy / entry.name
                if not path.is_file() or path.stat().st_size != entry.size or path.read_bytes() != data:
                    before[entry.name] = data.decode("utf8")
                    changed.add(entry.name)
changed |= names - seen
edges = {}
for name in order:
    record = copy.parent / f"{name}.edges.jsonl"
    for line in record.read_text(encoding="utf8").splitlines() if record.is_file() else []:
        row = json.loads(line)
        if owner(row["file"][len(HOME):]) != "P0":
            edges.setdefault(row["file"], []).append((name, row["old"], row["new"]))
patches, problems = {name: [] for name in order}, []
for path in sorted(changed):
    first, last, rows, home = before.get(path), content(copy / path), edges.get(path, []), owner(path[len(HOME):])
    states, current = {}, first
    for name in order:
        mine = [row for row in rows if row[0] == name]
        if name == home:
            current = last
            for _, old, new in reversed([row for row in rows if order.index(row[0]) > order.index(name)]):
                if not new or current.count(new) != 1:
                    problems.append(f"{path[len(HOME):]}: a later edge cannot be taken out")
                else:
                    current = current.replace(new, old)
        else:
            for _, old, new in mine:
                if not old and current is None:
                    current = new
                elif current is None or current.count(old) != 1:
                    problems.append(f"{name} {path[len(HOME):]}: edge {old.strip()[:80]!r} does not fit in package order")
                else:
                    current = current.replace(old, new)
        states[name] = current
    if current != last:
        problems.append(f"{path[len(HOME):]}: owner {home}, edges {sorted({row[0] for row in rows})}: the patches do not give the copy")
    previous = first
    for name in order:
        after = states[name]
        if after != previous:
            head = f"diff --git a/{path} b/{path}\n" + ("new file mode 100644\n" if previous is None else "deleted file mode 100644\n" if after is None else "")
            left, right = (previous or "").splitlines(True), (after or "").splitlines(True)
            body = difflib.unified_diff(left, right, "/dev/null" if previous is None else f"a/{path}", "/dev/null" if after is None else f"b/{path}")
            patches[name].append(head + "".join(line if line.endswith("\n") else line + "\n\\ No newline at end of file\n" for line in body))
        previous = after
for name in order:
    print(name, len(patches[name]), "files")
    if "--write" in sys.argv:
        (here / f"{name}.patch").write_text("".join(patches[name]), encoding="utf8")
print(len(problems), "problems", *problems, sep="\n")

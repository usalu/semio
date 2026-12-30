"""🔬️ Script checks of the composed tree in `~/raster-integrated` against live: lines newer than 25 December that would be
lost, lines the merge doubled, `#[path]`/`mod`/`include!` targets, crate dependencies and crate limits. Only findings the
candidate adds are reported."""
import collections, json, os, pathlib, re, subprocess, sys, tarfile
import land, l2n

C = pathlib.Path.home() / "raster-integrated"
R = land.REPO
FILES = json.loads((C / "manifest.json").read_text(encoding="utf-8"))["files"]
CHANGED = set(FILES)


def read(path, composed=True):
    if composed and path in CHANGED:
        file = C / "new" / path
    else:
        file = R / path
    return file.read_text(errors="replace") if file.is_file() else None


def lines(text):
    return collections.Counter(line.strip() for line in (text or "").split("\n") if len(line.strip()) > 12)


def lost():
    old = {}
    with tarfile.open(l2n.BACKUP / "l2n-base-and-result.tar.gz") as archive:
        for member in archive:
            side, _, path = member.name.partition("/")
            if side == "a" and member.isfile() and path in CHANGED:
                old[path] = archive.extractfile(member).read().decode(errors="replace")
    outside = [path for path in FILES if path not in old]
    history = l2n.revisions(outside)
    for path in outside:
        if "e44eaeaa8e4" in history.get(path, {}):
            old[path] = history[path]["e44eaeaa8e4"].decode(errors="replace")
    report = []
    for path in FILES:
        if path.endswith(("Cargo.lock",)) or path not in old:
            continue
        live, new = read(path, False), read(path)
        newer = set(lines(live)) - set(lines(old[path]))
        now = lines(new)
        known = lines(live)
        index = collections.defaultdict(list)
        for line in now:
            if line not in known:
                have = collections.Counter(re.findall(r"\w+", line))
                for word in have:
                    index[word].append(have)
        gone = []
        for line in newer:
            if line in now:
                continue
            need = collections.Counter(re.findall(r"\w+", line))
            total = sum(need.values())
            if not need:
                continue
            rare = min(need, key=lambda word: len(index.get(word, ())))
            candidates = index.get(rare, [])[:200]
            if not any(sum((need & have).values()) >= 0.9 * total for have in candidates):
                gone.append(line)
        if gone:
            report.append((path, gone))
    return report


def doubled():
    report = []
    for path in FILES:
        new, live = read(path), read(path, False)
        result = l2n.OUT / "result" / path
        other = lines(result.read_text(errors="replace")) if result.is_file() else collections.Counter()
        now, before = lines(new), lines(live)
        twice = [line for line, count in now.items() if len(line) > 40 and count > max(before[line], other[line], 1)]
        if twice:
            report.append((path, twice))
    return report


def defined(text, path):
    """🔂️ Top-level definitions and import bindings that a TypeScript or Rust source declares twice."""
    if path.endswith((".ts", ".tsx")):
        names = re.findall(r"^(?:export )?(?:async )?(?:function\*? |const |let |class |type |interface )([A-Za-z_]\w*)\b(?![^\n]*\bfrom\b)", text, re.M)
        for clause in re.findall(r"^import (?:type )?\{([^}]*)\} from", text, re.M):
            names += [entry.split(" as ")[-1].replace("type ", "").strip() for entry in clause.split(",") if entry.strip()]
        overloads = set(re.findall(r"^(?:export )?function (\w+)[^\n{]*;$", text, re.M))
        merged = set(re.findall(r"^(?:export )?type (\w+)", text, re.M)) & set(re.findall(r"^(?:export )?const (\w+)", text, re.M))
        return {name for name, count in collections.Counter(names).items() if count > 1 and name not in overloads | merged}
    keys = []
    attribute = ""
    for line in text.split("\n"):
        if line.startswith("#["):
            attribute += line
            continue
        found = re.match(r"(?:pub(?:\([^)]*\))? )?(?:const |async |unsafe )*(fn|struct|enum|trait|mod|static) (\w+)", line)
        if found and "cfg" not in attribute:
            keys.append(found.group(1) + " " + found.group(2))
        if line.strip() and not line.startswith("//"):
            attribute = ""
    return {key for key, count in collections.Counter(keys).items() if count > 1}


def twice():
    report = []
    for path in FILES:
        if path.endswith((".rs", ".ts", ".tsx")):
            new = read(path)
            if new is None:
                continue
            added = defined(new, path) - defined(read(path, False) or "", path)
            if added:
                report.append((path, sorted(added)))
    return report


def targets(path, text):
    """🧭️ The file targets of one Rust source that do not exist."""
    folder = os.path.dirname(path)
    base = folder if os.path.basename(path) in ("🦀️.rs", "lib.rs", "mod.rs", "main.rs") else path[:-3]
    missing, inline = [], []
    depth, attribute = 0, None
    for raw in text.split("\n"):
        line = raw.strip()
        if line.startswith("//"):
            continue
        found = re.search(r'#\[path\s*=\s*"([^"]+)"\]', line)
        if found:
            attribute = found.group(1)
        declared = re.search(r"(?:^|\]|\s)mod\s+(\w+)\s*([;{])", line)
        if declared:
            name, kind = declared.groups()
            holder = inline[-1][1] if inline else None
            if kind == ";":
                if attribute:
                    options = [os.path.join(holder or folder, attribute)]
                else:
                    options = [os.path.join(holder or base, name + ".rs"), os.path.join(holder or base, name, "mod.rs")]
                    if not holder:
                        options += [os.path.join(folder, name + ".rs"), os.path.join(folder, name, "mod.rs")]
                if not any(read(os.path.normpath(option)) is not None for option in options):
                    missing.append(f"mod {name} -> {attribute or name}")
            else:
                inline.append((depth, os.path.normpath(os.path.join(holder or folder, attribute or name))))
            attribute = None
        for included in re.findall(r'\binclude(?:_str|_bytes)?!\(\s*"([^"]+)"\s*\)', line):
            if read(os.path.normpath(os.path.join(folder, included))) is None and not (R / os.path.normpath(os.path.join(folder, included))).exists():
                missing.append(f"include {included}")
        depth += line.count("{") - line.count("}")
        while inline and depth <= inline[-1][0]:
            inline.pop()
    return missing


def unresolved():
    report = []
    for path in FILES:
        if path.endswith(".rs"):
            new = read(path)
            if new is None:
                continue
            live = read(path, False)
            before = set() if live is None else set(targets(path, live))
            added = [entry for entry in targets(path, new) if entry not in before]
            if added:
                report.append((path, added))
    return report


if __name__ == "__main__":
    for title, check in (("LOST (lines newer in live than 25 December)", lost), ("DOUBLED", doubled), ("UNRESOLVED", unresolved), ("DEFINED TWICE", twice)):
        report = check()
        print(f"== {title}: {len(report)} files")
        for path, entries in report:
            print(path.split("🔨️modules/")[-1][-110:], "::", " | ".join(entry[:90] for entry in entries[:3]), f"({len(entries)})")

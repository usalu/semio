"""🔀️ Three-way classification of the never-landed l2n delta against current live. The l2 tree was cloned from live on
24 December at 07:56 (`freeze-l2-2026-12-24.py`, `CLONED`), so a file's base is the content at that moment, and it is used
only when proven: every change of the file comes from named patches that reverse cleanly on the result, or nobody changed the
file between commit bcf017ebf0b (24 December 06:04) and e44eaeaa8e4 (25 December 01:02). Without a proven base a file is
`two-way`: its owner ports by intent. Writes `l2n-merge-2026-12-27/{plugin,renderer,raster,other}.txt`, `removals.txt`, and
under `~/.l/l2n` `base/`, `result/`, `merged/`, `conflicts/`; `resolved/` and `live-wins-*` are left alone."""
import collections, hashlib, json, pathlib, re, shutil, subprocess, sys, tarfile, tempfile
import land

TICKET = pathlib.Path(__file__).resolve().parent
BACKUP = pathlib.Path.home() / "semio-raster-l2n-backup"
OUT = pathlib.Path.home() / ".l" / "l2n"
LISTS = TICKET / "l2n-merge-2026-12-27"
FORKS = ("bcf017ebf0b", "142d9e7a858", "e44eaeaa8e4", "efdf149e663", "fc3819f4fcd", "a654c062bcc", "d9a463a0f42")
OWNERS = {"plugin": "new agent: plugin, store, value, replication, kernel Rust", "renderer": "ae26c5eb8112e9deb: renderer, shell, ui TypeScript", "raster": "a5124e75a1a686cb5: raster plugin, surface paint, pixels", "other": "a088d92bc89e8eee2: everything else"}


def owner(path):
    if "🖨️raster" in path or "🎨️paint/" in path or "🔲️pixels/" in path:
        return "raster"
    script = path.endswith((".ts", ".tsx", ".js", ".mjs", ".cjs", ".css"))
    if any(part in path for part in ("📺️renderer/", "🖱️ui/", "🖼️canvas/")) and not path.endswith((".rs", ".toml", ".lock")):
        return "renderer"
    if not script and any(part in path for part in ("🔨️modules/🔌️plugin/", "🏪️store/", "🌱️value/", "🔁️replication", "🎠️kernel/", "🎭️actor/")):
        return "plugin"
    return "other"


def revisions(paths):
    """🧾️ Every path's content at every fork candidate, read through one `git cat-file` (which changes nothing)."""
    names = [f"{rev}:{path}" for path in paths for rev in FORKS]
    output = subprocess.run(["git", "-C", str(land.REPO), "cat-file", "--batch"], input="".join(name + "\n" for name in names).encode(), capture_output=True, check=True).stdout
    found, position = collections.defaultdict(dict), 0
    for name in names:
        end = output.index(b"\n", position)
        header = output[position:end].split()
        position = end + 1
        if header[-1] == b"missing":
            continue
        size = int(header[-1])
        rev, path = name.split(":", 1)
        found[path][rev] = output[position:position + size]
        position += size + 1
    return found


def patches():
    """🧩️ The patches that built l2n, in order, and the path ends that were merged by hand."""
    first = (TICKET / "freeze-l2-2026-12-24.py").read_text(encoding="utf-8")
    second = (TICKET / "freeze-l2n-2026-12-24.py").read_text(encoding="utf-8")
    names = json.loads("[" + re.search(r"^PATCHES = \[(.*?)\]", first, re.M | re.S).group(1).rstrip().rstrip(",") + "]")
    hand = json.loads("[" + re.search(r"^HAND = \((.*?)\)", first, re.M | re.S).group(1) + "]")
    later = re.findall(r'^    \("([^" ]+?)\.patch', second[second.index("PATCHED = ["):], re.M)
    sections, order = collections.defaultdict(list), []
    for name in names + [name for name in later if name not in names]:
        file = TICKET / f"{name}.patch"
        if not file.is_file():
            continue
        order.append(name)
        for part in re.split(r"(?m)^(?=--- [^\n]*\n\+\+\+ )", file.read_text(encoding="utf-8", errors="surrogateescape")):
            found = re.search(r"(?m)^\+\+\+ (?:b|new|l2n?)/([^\t\n]+)", part)
            if found:
                body = re.split(r"(?m)^(?=diff |Only in )", part)[0]
                sections[found.group(1)].append((name, body))
    return sections, tuple(hand), order


def unpatched(result, parts, scratch):
    """⏪️ `result` with every part reversed, newest first, or None when one does not reverse exactly."""
    target = scratch / "unpatched"
    target.write_bytes(result)
    for _, body in reversed(parts):
        (scratch / "part.diff").write_text(body, encoding="utf-8", errors="surrogateescape")
        run = subprocess.run(["patch", "-R", "-f", "-s", "-F1", "-r", str(scratch / "rejected"), str(target), str(scratch / "part.diff")], capture_output=True)
        if run.returncode:
            return None
    return target.read_bytes() if target.is_file() else None


def proven_base(path, result, archived, versions, parts, hand, overlaid, scratch):
    """The base and why it is proven, or None and why no base is."""
    stable = versions.get("bcf017ebf0b")
    if stable is not None and stable == versions.get("e44eaeaa8e4"):
        return stable, "unchanged 24 06:04 to 25 01:02"
    if parts and path not in overlaid and not path.endswith(hand):
        rebuilt = unpatched(result, parts, scratch)
        if rebuilt is not None and rebuilt != result:
            known = [rev for rev, content in [*versions.items(), ("archive", archived)] if content == rebuilt]
            return rebuilt, f"reversed {len(parts)} named patch(es)" + (f", equals {known[0]}" if known else "")
    return None, "from l1 or merged by hand" if path in overlaid or path.endswith(hand) else "changed around the fork and the named patches do not reverse"


def removed(before, after):
    """✂️ The lines `after` no longer has, as often as it lost them."""
    lost = collections.Counter(before.decode(errors="replace").split("\n")) - collections.Counter(after.decode(errors="replace").split("\n"))
    return [line for line, count in lost.items() if len(line.strip()) > 3 for _ in range(count)]


def conflict_text(sides, scratch):
    for label, content in sides:
        (scratch / label).write_bytes(content or b"")
    return subprocess.run(["git", "merge-file", "-p", "--diff3", "-L", "live", "-L", "l2n-base", "-L", "l2n-result", *(str(scratch / label) for label, _ in sides)], capture_output=True).stdout


def classify(path, live, old, new, scratch):
    """The class, the merged content when it merges, and a note."""
    if live == new:
        return "equivalent", None, ""
    if old is not None and live is None:
        return ("equivalent", None, "removed in both") if new is None else ("obsolete", None, "live no longer has the file (moved or removed)")
    if path.endswith("Cargo.lock"):
        merged, reason = land.merge(path, live, old, new, scratch)
    elif live == old:
        return "clean", new, "live unchanged since the l2n base" if old is not None else "new file"
    else:
        merged, reason = land.merge(path, live, old, new, scratch)
    if reason:
        return "conflict", None, reason
    return ("equivalent", None, "every l2n change already in live") if merged == live else ("clean", merged, "merged with live's later edits")


def main():
    rows = json.loads((BACKUP / "l2n-whole-against-live-2026-12-25.base.json").read_text(encoding="utf-8"))["rows"]
    wanted = {row["path"]: row for row in rows}
    sides = {"a": {}, "b": {}}
    with tarfile.open(BACKUP / "l2n-base-and-result.tar.gz", "r:gz") as archive:
        for member in archive:
            side, _, path = member.name.partition("/")
            if member.isfile() and side in sides and path in wanted:
                sides[side][path] = archive.extractfile(member).read()
    for folder_name in ("base", "result", "merged", "conflicts"):
        shutil.rmtree(OUT / folder_name, ignore_errors=True)
    history = revisions(sorted(wanted))
    bases = collections.Counter()
    sections, hand, _ = patches()
    overlaid = {entry["path"] for entry in json.loads((TICKET / "landing-l2n-2026-12-24.manifest.json").read_text(encoding="utf-8"))["entries"] if "l1" in str(entry.get("from", ""))}
    provenance = (TICKET / "l2n-provenance-2026-12-24.md").read_text(encoding="utf-8")
    overlaid |= {found.group(1) for found in re.finditer(r"(?m)^\| \w \| \w+ \| `([^`]+)` \| [^|\n]*\bl1 \(", provenance)}
    removals = collections.defaultdict(list)
    listed = collections.defaultdict(list)
    wrong = []
    with tempfile.TemporaryDirectory() as folder:
        scratch = pathlib.Path(folder)
        for path, row in sorted(wanted.items()):
            old, new, live = sides["a"].get(path), sides["b"].get(path), land.read(land.REPO / path)
            if row["action"] == "new":
                old = None
            if row["action"] == "delete":
                new = None
            for content, key in ((old, "base"), (new, "result")):
                if row[key] and (content is None or hashlib.sha256(content).hexdigest() != row[key]):
                    wrong.append((path, key))
            archived, parts, why = old, sections.get(path, []), ""
            two_way = False
            if old is not None and new is not None:
                old, why = proven_base(path, new, archived, history.get(path, {}), parts, hand, overlaid, scratch)
                two_way = old is None
                bases[re.sub(r"\d+ named|, equals \w+", "named", why)] += 1
            if two_way:
                old = archived
                kind, merged, note = ("equivalent", None, "") if live == new else ("two-way", None, why)
            elif old is not None and old == new:
                kind, merged, note = "equivalent", None, "l2n never changed it"
            else:
                kind, merged, note = classify(path, live, old, new, scratch)
                note = f"{note}; base: {why}" if why else note
            if parts and kind != "equivalent":
                note += "; patches: " + ", ".join(name for name, _ in parts)
            if kind == "clean" and live is not None and merged is not None:
                lost = removed(live, merged)
                if lost:
                    recent = collections.Counter((archived or b"").decode(errors="replace").split("\n"))
                    backed = {line[1:] for _, body in parts for line in body.split("\n") if line.startswith("-")}
                    newer = [line for line in lost if not recent[line]]
                    removals[owner(path)].append((path, lost, set(newer), backed))
                    if newer:
                        kind, note = "conflict", f"the merge would remove {len(newer)} line(s) newer in live than 25 December; " + note
                        merged = None
            listed[owner(path)].append((kind, path, note))
            if kind == "equivalent":
                continue
            copies = [("base", None if two_way else old), ("result", new)]
            if kind == "clean":
                copies.append(("merged", merged))
            if kind == "conflict" and None not in (live, old, new) and not path.endswith("Cargo.lock"):
                copies.append(("conflicts", conflict_text((("live", live), ("base", old), ("new", new)), scratch)))
            for name, content in copies:
                if content is not None:
                    target = OUT / name / path
                    target.parent.mkdir(parents=True, exist_ok=True)
                    target.write_bytes(content)
    LISTS.mkdir(exist_ok=True)
    order = ("conflict", "two-way", "obsolete", "clean", "equivalent")
    for name, title in OWNERS.items():
        entries = listed.get(name, [])
        counts = collections.Counter(kind for kind, _, _ in entries)
        text = f"# l2n merge, {title}\n# " + ", ".join(f"{kind} {counts[kind]}" for kind in order) + "\n# class<TAB>path<TAB>note; base/result/merged/conflicts copies under ~/.l/l2n/<kind>/<path>\n"
        text += "".join(f"{kind}\t{path}\t{note}\n" for kind, path, note in sorted(entries, key=lambda entry: (order.index(entry[0]), entry[1])))
        (LISTS / f"{name}.txt").write_text(text, encoding="utf-8")
        print(name, dict(counts))
    lines = ["# every line a clean merge takes out of live; [unbacked]: no named patch removes it; [NEWER]: not in live of 25 December (the file was moved to conflict)"]
    for name, entries in sorted(removals.items()):
        for path, lost, newer, backed in entries:
            lines.append(f"\n## {name}\t{path}")
            lines += [("[NEWER] " if line in newer else "" if line in backed else "[unbacked] ") + line for line in lost]
    (LISTS / "removals.txt").write_text("\n".join(lines) + "\n", encoding="utf-8", errors="replace")
    print("removals in", sum(len(v) for v in removals.values()), "files")
    print("bases", dict(bases))
    print(len(wanted), "files;", len(wrong), "archive contents differ from the manifest", wrong[:3])


if __name__ == "__main__":
    main()

"""🛬️ Lands a frozen candidate on a moving tree: each touched file is merged three ways against the frozen base, so others'
edits stay. A `Cargo.lock` is not merged as text: live's version is kept and only the candidate's workspace-package
entries are applied to it, with every third-party version and checksum unchanged. `land.py NAME` previews; `--write` lands; `--back-out` removes the candidate the same way. Nothing is written
when any file conflicts. Reads `NAME.trees.tar.gz`; `--root` defaults to the repository."""
import argparse, fnmatch, hashlib, json, os, pathlib, re, subprocess, sys, tarfile, tempfile

try:
    import tomllib
except ModuleNotFoundError:
    from pip._vendor import tomli as tomllib

TICKET = pathlib.Path(__file__).resolve().parent
REPO = TICKET.parents[6]


def trees(name):
    sides = {"base": {}, "new": {}}
    with tarfile.open(TICKET / f"{name}.trees.tar.gz", "r:gz") as archive:
        for member in archive.getmembers():
            side, path = member.name.split("/", 1)
            sides[side][path] = archive.extractfile(member).read()
    return sides["base"], sides["new"]


def read(path):
    return path.read_bytes() if path.is_file() else None


def lock(content):
    """🔒️ A lockfile as its header and its `[[…]]` and `[metadata]` sections, without the blank lines between them."""
    parts = [part.strip("\n") for part in re.split(r"(?m)^(?=\[)", content.decode())]
    return parts[0], parts[1:]


def field(block, key):
    found = re.search(rf'^{key} = "([^"]*)"', block, re.M)
    return found.group(1) if found else None


def dependencies(block):
    found = re.search(r"^dependencies = \[\n(.*?)^\]", block, re.M | re.S)
    entries = re.findall(r'"([^"]+)"', found.group(1)) if found else []
    names = [entry.split()[0] for entry in entries]
    return {name if names.count(name) == 1 else entry: entry for name, entry in zip(names, entries)}


def with_dependencies(block, entries):
    text = "dependencies = [\n" + "".join(f' "{entry}",\n' for entry in sorted(entries.values())) + "]" if entries else ""
    if re.search(r"^dependencies = \[", block, re.M):
        return re.sub(r"^dependencies = \[\n.*?^\]", lambda _: text, block, flags=re.M | re.S).rstrip("\n")
    return f"{block}\n{text}" if text else block


def canonical(content):
    """📐️ The lockfile with every dependency list in cargo's order."""
    header, blocks = lock(content)
    blocks = [with_dependencies(block, dependencies(block)) if re.search(r"^dependencies = \[", block, re.M) else block for block in blocks]
    return ("\n\n".join([header, *blocks]) + "\n").encode()


def packages(blocks):
    return [block for block in blocks if block.startswith("[[package]]")]


def workspace(blocks):
    return {field(block, "name"): block for block in packages(blocks) if field(block, "source") is None}


def third_party(blocks):
    return sorted(block for block in packages(blocks) if field(block, "source") is not None)


def identity(block):
    return block and (field(block, "version"), field(block, "source"), dependencies(block))


def merge_lock(live, old, new):
    """🔒️ Live's lockfile with the candidate's workspace-package changes, and None; or None and why they do not fit."""
    before, after = lock(old)[1], lock(new)[1]
    if third_party(before) != third_party(after):
        return None, "the candidate itself changes third-party entries"
    header, blocks = lock(live)
    kept = third_party(blocks)
    was, wanted, here = workspace(before), workspace(after), workspace(blocks)
    changed, touched = False, []
    for name in sorted(set(was) | set(wanted)):
        first, last, block = was.get(name), wanted.get(name), here.get(name)
        if identity(first) == identity(last) or identity(block) == identity(last):
            continue
        if last is None:
            if identity(block) != identity(first):
                return None, f"removes {name}, which someone else edited"
            blocks.remove(block)
            changed = True
            continue
        if block is None:
            if first is not None:
                return None, f"edits {name}, which live's lock no longer holds"
            position = next((index for index, other in enumerate(blocks) if not other.startswith("[[package]]") or field(other, "name") > name), len(blocks))
            blocks.insert(position, last)
            touched.append((name, dependencies(last)))
            changed = True
            continue
        had, wants, have = dependencies(first or ""), dependencies(last), dependencies(block)
        for gone in had.keys() - wants.keys():
            have.pop(gone, None)
        added = {key: wants[key] for key in wants.keys() - had.keys() if key not in have}
        have.update(added)
        edited = with_dependencies(block, have)
        if first and field(first, "version") != field(last, "version"):
            if field(block, "version") != field(first, "version"):
                return None, f"changes the version of {name}, which someone else changed too"
            edited = edited.replace(f'version = "{field(first, "version")}"', f'version = "{field(last, "version")}"', 1)
        if edited != block:
            blocks[blocks.index(block)] = edited
            touched.append((name, added))
            changed = True
    if not changed:
        return live, None
    held = {}
    for block in packages(blocks):
        held.setdefault(field(block, "name"), []).append(field(block, "version"))
    for name, added in touched:
        block = workspace(blocks)[name]
        entries = dependencies(block)
        for key in added:
            crate = key.split()[0]
            versions = held.get(crate, [])
            if len(versions) == 1:
                entries[key] = crate
            elif not (len(entries[key].split()) > 1 and entries[key].split()[1] in versions):
                return None, f"{name} needs {crate}, which live's lock does not hold unambiguously"
        blocks[blocks.index(block)] = with_dependencies(block, entries)
    for name in was.keys() - wanted.keys():
        users = [field(block, "name") for block in packages(blocks) if name in dependencies(block)]
        if name not in held and users:
            return None, f"removes {name}, which {', '.join(users)} still uses"
    assert third_party(blocks) == kept, "third-party entries changed"
    return ("\n\n".join([header, *blocks]) + "\n").encode(), None


def unique(pairs):
    keys = [key for key, _ in pairs]
    if len(keys) != len(set(keys)):
        raise ValueError("duplicate key " + next(key for key in keys if keys.count(key) > 1))
    return dict(pairs)


def malformed(path, content):
    """🧨️ Why a TOML, lock or JSON file does not parse strictly (duplicate tables and keys included), or None."""
    name = path.rsplit("/", 1)[-1]
    try:
        if name.endswith(".toml") or name == "Cargo.lock":
            tomllib.loads(content.decode("utf-8"))
        elif name.endswith(".json"):
            json.loads(content.decode("utf-8"), object_pairs_hook=unique)
    except (ValueError, UnicodeDecodeError) as error:
        return str(error)[:160]
    return None


def refusal(path, content, wanted):
    """🚧️ Why `content` must not be written: it does not parse although the candidate's own file does, or it differs from it."""
    reason = None if content is None else malformed(path, content)
    if reason and (content != wanted or not path.endswith(".json") or "🧫️" not in path):
        return "the result does not parse: " + reason
    return None


def merge(path, live, old, new, scratch):
    """The merged content and None, or None and the reason it cannot be merged."""
    if live == new:
        return live, None
    if path.endswith("Cargo.lock") and None not in (live, old, new):
        return merge_lock(live, old, new)
    if live == old:
        return new, None
    if old is None:
        return None, "added by the candidate and, differently, by someone else"
    if new is None:
        return None, "removed by the candidate, edited by someone else"
    if live is None:
        return None, "removed by someone else, edited by the candidate"
    for label, content in (("live", live), ("base", old), ("candidate", new)):
        (scratch / label).write_bytes(content)
    result = subprocess.run(["git", "merge-file", "-p", "-q", str(scratch / "live"), str(scratch / "base"), str(scratch / "candidate")], capture_output=True)
    if result.returncode == 0:
        return result.stdout, None
    return None, f"{result.returncode} overlapping hunk(s)" if 0 < result.returncode < 128 else result.stderr.decode(errors="replace").strip()


def reads(command, cwd, root):
    """📍️ Whether a build reads `root`: its manifest path decides, without one any source path or its working folder; the repo's data and cache folders, where sealed snapshots and materialized builds live, do not count."""
    words = command.split(" ")
    named = [words[index + 1] for index, word in enumerate(words[:-1]) if word == "--manifest-path"] + [word.split("=", 1)[1] for word in words if word.startswith("--manifest-path=")]
    for path in named or [cwd, *(word for word in words[1:] if word.startswith("/") and word.endswith(".rs"))]:
        full = pathlib.Path(os.path.normpath(os.path.join(cwd, path)))
        if full.is_relative_to(root) and not any(full.is_relative_to(root / data) for data in (".🧬semio", ".cache")):
            return True
    return False


REGISTRIES = ("🔒️dependencies.json", "📋️build-owners.json", "📋️project.json")


def named(path, content):
    """🗺️ The repository paths a registry file or a workspace manifest names."""
    if content is None:
        return set()
    text = content.decode("utf-8", "replace")
    folder = path.rsplit("/", 1)[0] + "/" if "/" in path else ""
    if path.endswith(REGISTRIES):
        found = {value for value in re.findall(r'"([^"\n{}*$]*/[^"\n{}*$]*(?:Cargo\.toml|\.json|\.ts))"', text) if not value.startswith(("http", "@"))}
        return {os.path.normpath(folder + value if value.startswith(".") else value) for value in found}
    if path.endswith("Cargo.toml"):
        members = tomllib.loads(text).get("workspace", {}).get("members", [])
        return {os.path.normpath(folder + member + "/Cargo.toml") for member in members if "*" not in member}
    return set()


def unlisted(root, result):
    """📇️ What the tree would name but not hold, or hold but not name, after writing `result` (path to content or None): only
    what the write itself adds."""
    def after(path):
        return result[path] if path in result else read(root / path)

    def there(path):
        return result[path] is not None if path in result else (root / path).exists()

    found = []
    for path, content in result.items():
        if content is None or not path.endswith(REGISTRIES + ("Cargo.toml",)) or malformed(path, content):
            continue
        live = read(root / path)
        before = set() if live is None or malformed(path, live) else named(path, live)
        found += [(path, f"names {entry}, which would not exist") for entry in sorted(named(path, content) - before) if not there(entry)]
    found += misplaced(root, result, after)
    owners = (after("📋️build-owners.json") or b"").decode("utf-8", "replace")
    for path, content in result.items():
        if content is None or (root / path).is_file():
            continue
        folder = os.path.dirname(path)
        if path.endswith("Cargo.toml") and "package" in tomllib.loads(content.decode()):
            explicit = tomllib.loads(content.decode())["package"].get("workspace")
            upward = [os.path.normpath(os.path.join(folder, explicit))] if explicit else [str(parent) for parent in pathlib.PurePosixPath(folder).parents]
            for candidate in upward:
                manifest = os.path.normpath(os.path.join(candidate, "Cargo.toml"))
                table = after(manifest) and tomllib.loads(after(manifest).decode()).get("workspace")
                if table is None:
                    continue
                relative = os.path.relpath(folder, os.path.dirname(manifest) or ".")
                if manifest != path and not any(fnmatch.fnmatchcase(relative, os.path.normpath(member)) for member in table.get("members", [])):
                    found.append((path, f"new crate is no member of {manifest}"))
                break
        if path.endswith("📋️project.json") and f'"{folder}"' not in owners:
            found.append((path, "new project has no owner entry in 📋️build-owners.json"))
    return found


def owner_of(folder, after):
    """🏠️ The workspace manifest a crate folder belongs to: the one it names, else the nearest one above it."""
    manifest = after(os.path.join(folder, "Cargo.toml"))
    explicit = manifest and tomllib.loads(manifest.decode()).get("package", {}).get("workspace")
    upward = [os.path.normpath(os.path.join(folder, explicit))] if explicit else [str(parent) for parent in pathlib.PurePosixPath(folder).parents]
    for candidate in upward:
        found = os.path.normpath(os.path.join(candidate, "Cargo.toml"))
        content = after(found)
        if content and "workspace" in tomllib.loads(content.decode()):
            return found
    return None


def misplaced(root, result, after):
    """🧭️ Members a written workspace manifest newly lists twice or lists although they belong to another workspace; text
    merges of member lists are where this comes from."""
    found = []
    for path, content in result.items():
        if content is None or not path.endswith("Cargo.toml") or malformed(path, content):
            continue
        table = tomllib.loads(content.decode()).get("workspace")
        if table is None:
            continue
        live = read(root / path)
        before = tomllib.loads(live.decode()).get("workspace", {}).get("members", []) if live and not malformed(path, live) else []
        members = table.get("members", [])
        folder = os.path.dirname(path)
        found += [(path, f"lists {member} twice") for member in sorted(set(members)) if members.count(member) > max(1, before.count(member))]
        for member in members:
            if member in before or "*" in member:
                continue
            crate = os.path.normpath(os.path.join(folder, member))
            if after(os.path.join(crate, "Cargo.toml")) is None:
                continue
            owner = owner_of(crate, after)
            if owner != path and crate != folder:
                found.append((path, f"lists {member}, which belongs to {owner}"))
    return found


EDITOR = "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor"


def proof_findings(folder):
    """🧾️ What `proofs.py` reports for a tree, one entry per id."""
    text = subprocess.run([sys.executable, "-B", str(TICKET / "proofs.py"), str(folder)], capture_output=True, text=True, check=True).stdout
    found = {f"duplicate proof row {line.split()[1]}" for line in text.splitlines() if line.startswith("DUPLICATE")}
    for label in ("migrated without proof", "proof without wire", "publication without proof"):
        listed = re.search(rf"{label.removeprefix('publication ')}:? (\[[^\]]*\])", [line for line in text.splitlines() if line.startswith(label.split()[0])][-1])
        found |= {f"{label}: {name}" for name in re.findall(r"'([^']+)'", listed.group(1))}
    return found


def unproven(root, result):
    """⚖️ Proof-table faults a write adds to the raster editor: duplicate rows, rows without a wire id, tools or publications
    without a proof."""
    if not any(path.startswith(EDITOR) and path.endswith(".rs") for path in result) or not (root / EDITOR / "🖥️app/🦀️.rs").is_file():
        return []
    before = proof_findings(root)
    with tempfile.TemporaryDirectory() as scratch:
        copy = pathlib.Path(scratch)
        for file in (root / EDITOR).rglob("*.rs"):
            (copy / file.relative_to(root)).parent.mkdir(parents=True, exist_ok=True)
            (copy / file.relative_to(root)).write_bytes(file.read_bytes())
        for path, content in result.items():
            if path.startswith(EDITOR) and path.endswith(".rs"):
                (copy / path).parent.mkdir(parents=True, exist_ok=True)
                (copy / path).write_bytes(content) if content is not None else (copy / path).unlink(missing_ok=True)
        return [(EDITOR, finding) for finding in sorted(proof_findings(copy) - before)]


def builds():
    """🚧️ Running cargo and rustc processes that read the repository; a tree must not change under them."""
    environment = {**os.environ, "LC_ALL": "en_US.UTF-8"}
    listing = subprocess.run(["ps", "-axww", "-o", "pid=,command="], capture_output=True, env=environment, check=True).stdout.decode(errors="replace").splitlines()
    found = []
    for line in listing:
        pid, _, command = line.strip().partition(" ")
        command = command.strip()
        if pathlib.PurePosixPath(command.split(" ")[0]).name not in ("cargo", "rustc", "clippy-driver", "rustdoc"):
            continue
        folder = subprocess.run(["lsof", "-a", "-p", pid, "-d", "cwd", "-F", "n0"], capture_output=True, env=environment).stdout.decode(errors="replace")
        cwd = next((part.strip("\n")[1:] for part in folder.split("\0") if part.strip("\n").startswith("n")), None)
        if cwd is None or reads(command, cwd, REPO):
            found.append(f"{pid} {command[:160]}")
    return found


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("name")
    parser.add_argument("--write", action="store_true")
    parser.add_argument("--no-hub", action="store_true", help="write importers although the hub does not hold the new files yet")
    parser.add_argument("--back-out", action="store_true")
    parser.add_argument("--partial", action="store_true", help="the root holds only the touched files: skip the registry path check")
    parser.add_argument("--root", type=pathlib.Path, default=REPO)
    args = parser.parse_args()
    base, new = trees(args.name)
    if args.back_out:
        base, new = new, base
    paths = sorted(set(base) | set(new))
    plan, conflicts, merged, locks, present = [], [], [], [], 0
    with tempfile.TemporaryDirectory() as scratch:
        for path in paths:
            old, wanted, live = base.get(path), new.get(path), read(args.root / path)
            content, reason = merge(path, live, old, wanted, pathlib.Path(scratch))
            if not reason and content != live:
                reason = refusal(path, content, wanted)
            if reason:
                conflicts.append((path, reason))
                continue
            if content == live:
                present += 1
                continue
            if path.endswith("Cargo.lock") and None not in (live, old, wanted):
                locks.append(path)
            if live != old:
                merged.append(path)
            plan.append((path, live, content))
    written = {path: content for path, _, content in plan}
    notes = [] if args.partial else unproven(args.root, written)
    conflicts += [] if args.partial else unlisted(args.root, written)
    conflicts += [entry for entry in notes if entry[1].startswith(("duplicate", "proof without wire"))]
    for _, finding in notes:
        print("proof table:", finding)
    for path in merged:
        print("merged with others' edits:", path)
    for path in locks:
        print("lockfile, workspace entries applied to live's, third-party entries unchanged:", path)
    for path, reason in conflicts:
        print("CONFLICT:", path, "-", reason)
    print(f"{len(paths)} files: {len(plan)} to write ({len(merged)} of them merged), {present} already there, {len(conflicts)} conflicting")
    if conflicts:
        sys.exit(1)
    real = args.root.resolve() == REPO
    if real:
        import ledger
        ledger.report()
    if not args.write:
        print("preview only; add --write to apply")
        return
    if args.root.resolve() == REPO and builds():
        sys.exit("nothing written, a build is running: " + "; ".join(builds()))
    created = [path for path, live, content in plan if live is None and content is not None]
    if real and not args.back_out and created and len(created) < len(plan):
        plan = [row for row in plan if row[0] in set(created)]
        print(f"writing the {len(created)} new files only; run again once the hub holds them, then the files that import them follow")
    elif real and not args.back_out and not args.no_hub:
        added = [path for path, content in new.items() if path not in base and (args.root / path).is_file()]
        import hubnew
        held = {row["path"] for start in range(0, len(added), 60) for row in hubnew.read(added[start:start + 60])["rows"] if "base64" in row}
        if set(added) - held:
            sys.exit(f"nothing written: the hub does not hold {len(set(added) - held)} of the new files yet, for example {sorted(set(added) - held)[0]}; --no-hub overrides")
    stale = [path for path, live, _ in plan if read(args.root / path) != live]
    if stale:
        sys.exit("nothing written, these changed while planning; run again: " + ", ".join(stale))
    for path, live, content in plan:
        target = args.root / path
        if read(target) != live:
            sys.exit(f"stopped at {path}: it changed during the write; run again, landed files are recognised")
        if content is None:
            target.unlink()
            continue
        target.parent.mkdir(parents=True, exist_ok=True)
        staged = target.parent / ".land.tmp"
        staged.write_bytes(content)
        if target.exists():
            os.chmod(staged, target.stat().st_mode)
        os.replace(staged, target)
    total = hashlib.sha256()
    for path in paths:
        content = read(args.root / path)
        total.update(f"{hashlib.sha256(content).hexdigest() if content is not None else '-'} {path}\n".encode())
    print(f"written; tree {total.hexdigest()}")
    if real and not args.back_out:
        ledger.add(args.name)


if __name__ == "__main__":
    main()

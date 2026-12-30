"""Counts Rust tests per cargo package by walking each crate's module tree. Usage: python3 -I count-rustB-tests.py [overlay-dir] [packages...]
       python3 -I count-rustB-tests.py --unreached <folder> <out.tsv>   files with tests that no crate's module tree includes"""
import os, re, subprocess, sys
from pathlib import Path

ROOT = Path(__file__).resolve()
while not (ROOT / ".git").exists():
    ROOT = ROOT.parent
TICKET = Path(__file__).resolve().parent
OVERLAY = Path(sys.argv[1]) if len(sys.argv) > 1 and sys.argv[1] not in ("-", "--unreached") else None

def real(path):
    if OVERLAY:
        over = OVERLAY / os.path.relpath(path, ROOT)
        if over.is_file():
            return over
    return Path(path)

def exists(path):
    return real(path).is_file()

def manifest(text):
    data, table = {}, {}
    for line in text.splitlines():
        head = re.match(r"\s*(\[\[?)\s*([\w.\-]+)\s*\]\]?", line)
        if head:
            table = {}
            if head.group(1) == "[[":
                data.setdefault(head.group(2), []).append(table)
            else:
                data[head.group(2)] = table
            continue
        pair = re.match(r'\s*(name|path|autotests|test)\s*=\s*(?:"([^"]*)"|(true|false))', line)
        if pair:
            table[pair.group(1)] = pair.group(2) if pair.group(3) is None else pair.group(3) == "true"
    return data

def manifests():
    listed = subprocess.run(["git", "-C", str(ROOT), "ls-files", "-z", "-co", "--exclude-standard", "--", "*Cargo.toml"], capture_output=True, check=True).stdout.decode()
    found = {}
    for rel in filter(None, listed.split("\0")):
        path = ROOT / rel
        if "🎫️tickets" in rel or not path.is_file():
            continue
        data = manifest(path.read_text())
        if "package" in data:
            found[data["package"]["name"]] = (path, data)
    return found

TOKEN = re.compile(r'//[^\n]*|/\*.*?\*/|r(#*)".*?"\1|"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\])\'', re.S)
ITEM = re.compile(r'(?:#\[\s*path\s*=\s*"(?P<path>[^"]+)"\s*\]\s*(?:#\[[^\]]*\]\s*)*)?(?:pub(?:\([^)]*\))?\s+)?\bmod\s+(?P<name>\w+)\s*(?P<end>[;{])|include!\s*\(\s*"(?P<include>[^"]+)"\s*\)|(?P<brace>[{}])')
TEST = re.compile(r'#\[\s*(?:\w+\s*::\s*)*(?:test|async_test|wasm_bindgen_test)\s*(?:\([^\]]*\))?\s*\]')

def clean(text):
    def keep(match):
        token = match.group(0)
        if token.startswith("/"):
            return " "
        head = text[max(0, match.start() - 40):match.start()]
        if re.search(r'(path\s*=|include!\s*\()\s*$', head):
            return token
        return '""'
    return TOKEN.sub(keep, text)

def walk(entry):
    seen, tests, ignored, missing = set(), 0, 0, []
    queue = [(Path(entry), True)]
    while queue:
        file, owns_dir = queue.pop()
        file = Path(os.path.normpath(file))
        if file in seen or not exists(file):
            continue
        seen.add(file)
        text = clean(real(file).read_text(errors="replace"))
        tests += len(TEST.findall(text))
        ignored += len(re.findall(r'#\[\s*ignore\b', text))
        base = file.parent if owns_dir or file.name in ("mod.rs", "lib.rs", "main.rs") else file.parent / file.stem
        stack = []
        for match in ITEM.finditer(text):
            if match.group("brace"):
                if match.group("brace") == "{":
                    stack.append(None)
                elif stack:
                    stack.pop()
                continue
            if match.group("include"):
                queue.append((file.parent / match.group("include"), owns_dir))
                continue
            name, path = match.group("name"), match.group("path")
            if match.group("end") == "{":
                stack.append((name, path))
                continue
            inline, nested, moved = [], base, False
            for index, (outer, redirected) in enumerate(entry for entry in stack if entry):
                nested = (file.parent if index == 0 else nested) / redirected if redirected else nested / outer
                moved = moved or bool(redirected)
                inline.append(outer)
            if path:
                roots = [file.parent.joinpath(*inline), base.joinpath(*inline), file.parent / file.stem / Path(*inline or ["."]), file.parent]
                options = [root / path for root in ([nested] if moved else roots)]
            else:
                options = [nested / f"{name}.rs", nested / name / "mod.rs"]
            target = next((option for option in options if exists(os.path.normpath(option))), None)
            if target is None:
                missing.append((str(file.relative_to(ROOT)), path or name))
            else:
                queue.append((target, bool(path) or Path(target).name == "mod.rs"))
    return seen, tests, ignored, missing

def targets(path, data):
    home = path.parent
    lib = data.get("lib", {})
    entries = [home / lib.get("path", "src/lib.rs")]
    for kind in ("test", "bin"):
        entries += [home / target["path"] for target in data.get(kind, []) if "path" in target and target.get("test", True)]
    if data["package"].get("autotests", True):
        entries += sorted((home / "tests").glob("*.rs"))
    return [entry for entry in entries if exists(os.path.normpath(entry))]

def count(path, data):
    files, tests, ignored, missing = set(), 0, 0, []
    for entry in targets(path, data):
        seen, found, skipped, lost = walk(entry)
        files |= seen
        tests, ignored, missing = tests + found, ignored + skipped, missing + lost
    return files, tests, ignored, missing

def unreached(folder, known):
    """Files under folder holding tests that no crate reaches: (norm, path, tests, crate that should include it, reason)."""
    base, reached = ROOT / folder, {}
    for name, (path, data) in known.items():
        for file in count(path, data)[0]:
            reached.setdefault(file, []).append(name)
    sources = {}
    for home, folders, files in os.walk(base):
        folders[:] = [f for f in folders if f not in ("target", "node_modules")]
        for file in files:
            if file.endswith(".rs"):
                source = Path(home) / file
                sources[source] = clean(source.read_text(errors="replace"))
    rows = []
    for source, text in sources.items():
        tests = len(TEST.findall(text))
        if source in reached or not tests:
            continue
        parts = source.relative_to(base).parts
        norm = parts[1] if parts[0] == "🗿️artifacts" else parts[0]
        label = source.name if source.name != "🦀️.rs" else f"{source.parent.name}/{source.name}"
        referrers = [other for other, body in sources.items() if other != source and re.search(r'(?:path\s*=|include!\s*\()\s*"(?:[^"]*/)?' + re.escape(label) + '"', body)
                     and os.path.normpath(other.parent / re.search(r'(?:path\s*=|include!\s*\()\s*"((?:[^"]*/)?' + re.escape(label) + ')"', body).group(1)) == str(source)]
        crate, near = "", source.parent
        while not crate and near != base.parent:
            owners = sorted((len(file.parts), names[0]) for file, names in reached.items() if near in file.parents and len(names) == 1 and "test" not in names[0])
            crate, near = owners[0][1] if owners else "", near.parent
        if referrers:
            reason = "referred to by " + ", ".join(f"{other.relative_to(base)} ({'reached: the reference is conditional or inside a macro' if other in reached else 'itself unreached'})" for other in referrers)
        else:
            reason = "no mod or include! names it"
        rows.append((norm, str(source.relative_to(ROOT)), tests, crate, reason))
    return sorted(rows)

def batches():
    script = (TICKET / "run-rustB-batches.sh").read_text()
    for line in re.findall(r"^(?:run|norm) (\S+) (.*)$", script, re.M):
        yield line[0], line[1].replace("$n", "semio-s-plugin-norm").replace("$f", "semio-framework").split()

if __name__ == "__main__":
    known = manifests()
    if len(sys.argv) > 1 and sys.argv[1] == "--unreached":
        rows = unreached(sys.argv[2], known)
        Path(sys.argv[3]).write_text("norm\tpath\ttests\tcrate\treason\n" + "".join("\t".join(map(str, row)) + "\n" for row in rows))
        print(f"{len(rows)} files, {sum(row[2] for row in rows)} tests")
        raise SystemExit
    wanted = [("packages", sys.argv[2:])] if len(sys.argv) > 2 else list(batches())
    for batch, packages in wanted:
        total = skipped = 0
        rows = []
        for package in packages:
            if package not in known:
                rows.append(f"  {package}: NOT FOUND")
                continue
            _, tests, ignored, missing = count(*known[package])
            total, skipped = total + tests, skipped + ignored
            rows.append(f"  {package}: {tests}" + (f" ({ignored} ignored)" if ignored else "") + (f" [{len(missing)} modules unresolved]" if missing else ""))
        print(f"{batch}: {total} tests, {skipped} of them ignored")
        print("\n".join(rows))

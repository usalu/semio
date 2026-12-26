"""🔎️ Checks a static site folder before it is committed. Usage: check-site.py <folder>. Exit status 1 when anything is wrong.
Referenced files exist, packed parts match their manifest, no file is over 45 MB, nothing local or secret is in it, and the names are valid for Git and Pages."""
import getpass, gzip, hashlib, json, os, posixpath, re, sys, unicodedata, urllib.parse

LIMIT, TOTAL = 45 * 1000 * 1000, 300 * 1000 * 1000
KEPT = {"CNAME", "README.md", ".nojekyll"}
root = os.path.abspath(sys.argv[1])
problems, notes = [], []
files = {}
for directory, folders, names in os.walk(root):
    folders[:] = [f for f in folders if f != ".git"]
    for name in folders + names:
        if os.path.islink(os.path.join(directory, name)):
            problems.append(f"symbolic link: {name}")
    for name in names:
        path = os.path.relpath(os.path.join(directory, name), root).replace(os.sep, "/")
        files[path] = os.path.getsize(os.path.join(directory, name))


def read(path):
    with open(os.path.join(root, path), "rb") as handle:
        return handle.read()


for path, size in files.items():
    if unicodedata.normalize("NFC", path) != path:
        problems.append(f"name is not NFC: {path!r}")
    if any(unicodedata.category(c) == "Cc" or c in '<>:"\\|?*' for c in path) or any(part != part.strip() or part.endswith(".") for part in path.split("/")):
        problems.append(f"name is not portable: {path!r}")
    if len(path.encode()) > 240:
        problems.append(f"path longer than 240 bytes: {path}")
    if size > LIMIT:
        problems.append(f"over 45 MB: {path} ({size / 1e6:.1f} MB)")
    if path.endswith(".map"):
        problems.append(f"source map: {path}")
lowered = {}
for path in files:
    lowered.setdefault(path.lower(), []).append(path)
problems += [f"names differ only in case: {same}" for same in lowered.values() if len(same) > 1]
for name in ("index.html", ".nojekyll"):
    if name not in files:
        problems.append(f"missing {name}")


def target(base, reference):
    reference = urllib.parse.unquote(re.split(r"[?#]", reference)[0])
    return posixpath.normpath(reference.lstrip("/") if reference.startswith("/") else posixpath.join(posixpath.dirname(base), reference))


checked = 0


def expect(base, reference):
    global checked
    if not reference or re.match(r"(?i)([a-z][a-z0-9+.-]*:|//|#)", reference) or "${" in reference:
        return
    checked += 1
    if target(base, reference) not in files:
        problems.append(f"{base} names a missing file: {reference}")


for path in files:
    if path.endswith(".html"):
        html = re.sub(r"<script\b[^>]*>.*?</script>", lambda m: m.group(0).split(">")[0] + ">", read(path).decode("utf-8", "replace"), flags=re.S)
        for reference in re.findall(r"""\b(?:src|href)\s*=\s*["']([^"']+)["']""", html):
            expect(path, reference)
    elif "/assets/" in "/" + path and path.endswith((".js", ".mjs")):
        text = read(path).decode("utf-8", "replace")
        for reference in re.findall(r"""(?:\bfrom|\bimport)\s*\(?\s*["'](\.{1,2}/[^"'\n]+\.m?js)["']""", text):
            expect(path, reference)
        for reference in re.findall(r"""["'`]((?:/r/[0-9a-f]{12})?/assets/[A-Za-z0-9_.-]+\.(?:js|mjs|css|wasm|woff2?|ttf))["'`]""", text):
            expect(path, reference)
    elif path.endswith(".css"):
        for reference in re.findall(r"""url\(\s*["']?([^"')]+)["']?\s*\)""", read(path).decode("utf-8", "replace")):
            expect(path, reference)

# 🏷️ Releases: the start page names one release folder, and neither it nor that folder names a file of the root by a name the next release would reuse
start = read("index.html").decode("utf-8", "replace") if "index.html" in files else ""
releases = sorted(set(re.findall(r"/r/([0-9a-f]{12})/", start)))
if len(releases) != 1:
    problems.append(f"the start page names {len(releases)} release folders, not one")
reused = re.compile(r"""["'`(=]/(?:assets|🔌️plugin-modules|🧩️extension-modules|renderer-modules|🖼️assets)(?=[/"'`)?#])|["'`(=]assets/[A-Za-z0-9_-]+\.(?:m?js|css)\b|["']🧾️packed\.json["']|\["(?:🔌️plugin-modules|🧩️extension-modules)/""")
for path in files:
    if path in ("index.html", "404.html") or (releases and path.startswith(f"r/{releases[0]}/") and path.endswith((".js", ".mjs", ".css", ".html", ".json"))):
        found = reused.search(read(path).decode("utf-8", "replace"))
        if found:
            problems.append(f"{path} names a file a later release would reuse the name of: {found.group(0)}")
if "<!--recovery-->" not in start:
    problems.append("the start page cannot recover from a missing file")

packed = {}
listed = set()
manifests = [path for path in files if posixpath.basename(path) == "🧾️packed.json"]
for name in manifests:
    for entry in json.loads(read(name))["files"]:
        listed |= {part["path"] for part in entry["parts"]}
        parts = []
        for part in entry["parts"]:
            if part["path"] not in files:
                problems.append(f"packed part missing: {part['path']}")
                continue
            data = read(part["path"])
            if len(data) != part["bytes"] or hashlib.sha256(data).hexdigest() != part["sha256"]:
                problems.append(f"packed part differs from the manifest: {part['path']}")
            parts.append(data)
        try:
            whole = gzip.decompress(b"".join(parts))
        except Exception as error:
            problems.append(f"packed file does not unpack: {entry['path']} ({error})")
            continue
        if len(whole) != entry["bytes"] or hashlib.sha256(whole).hexdigest() != entry["sha256"]:
            problems.append(f"packed file differs from the manifest: {entry['path']}")
        packed[entry["path"]] = whole
if manifests:
    problems += [f"packed part not in a manifest: {p}" for p in files if re.search(r"\.gz\.\d+$", p) and p not in listed]
else:
    notes.append("no packed manifest")
for path in files:
    if path.endswith(".js") and "/🔌️plugin-modules/" in "/" + path:
        for reference in re.findall(r"""["'`]([A-Za-z0-9_]+\.core\d*\.wasm)["'`]""", read(path).decode("utf-8", "replace")):
            name = target(path, reference)
            checked += 1
            if name not in files and name not in packed:
                problems.append(f"{path} names a missing core: {reference}")

user = getpass.getuser().encode()
# every pattern is searched in UTF-8 and in UTF-16LE, ignoring case; a user name counts only between non-letters ("keyValueList" is not one)


def wide(text):
    return b"".join(re.escape(bytes([c])) + b"\\x00" for c in text)


patterns = {
    "user name": [re.compile(rb"(?<![A-Za-z])" + re.escape(user) + rb"(?![A-Za-z])", re.I),
                  re.compile(rb"(?<![A-Za-z]\x00)" + wide(user) + rb"(?![A-Za-z]\x00)", re.I)],
    "local path": [re.compile(rb"(?<![A-Za-z0-9._-])/(?:Users|home/(?!build/|web_user)|private/(?:tmp|var))/[A-Za-z0-9._-]{2,}|(?<![A-Za-z])[A-Z]:\\{1,2}Users\\{1,2}[A-Za-z0-9._-]{2,}", re.I),
                   re.compile(rb"(?:" + wide(b"/Users/") + rb"|[A-Za-z]\x00" + wide(b":\\Users\\") + rb")(?:[A-Za-z0-9._-]\x00){2,}", re.I)],
    "private key": [re.compile(rb"-----BEGIN [A-Z ]*PRIVATE KEY-----\s*[A-Za-z0-9+/]{40}")],
    "token": [re.compile(rb"(?<![A-Za-z0-9_-])(?:ghp_[A-Za-z0-9]{30,}|github_pat_[A-Za-z0-9_]{40,}|sk-ant-[A-Za-z0-9_-]{30,}|sk-proj-[A-Za-z0-9_-]{30,}|AKIA[0-9A-Z]{16})")],
    "inline source map": [re.compile(rb"sourceMappingURL=data:")],
}
# the files themselves, and what is inside every gzip stream: packed parts are searched unpacked
contents = {p: (lambda p=p: read(p)) for p in files if p not in KEPT and not re.search(r"\.gz\.\d+$", p)}
contents.update({p + " (unpacked)": (lambda data=data: data) for p, data in packed.items()})
for path, load in contents.items():
    data = load()
    if data[:2] == b"\x1f\x8b":
        try:
            data = gzip.decompress(data)
        except Exception:
            problems.append(f"gzip stream does not unpack: {path}")
    for label, variants in patterns.items():
        for pattern in variants:
            found = pattern.search(data)
            if found:
                around = data[max(0, found.start() - 30):found.end() + 40].decode("utf-8", "replace").replace("\n", " ")
                problems.append(f"{label} in {path}: {around!r}")
                break

total = sum(files.values())
if total > TOTAL:
    problems.append(f"site is {total / 1e6:.0f} MB")
biggest = max(files, key=files.get)
print(f"{len(files)} files, {total / 1e6:.1f} MB, biggest {biggest} ({files[biggest] / 1e6:.1f} MB), {checked} references checked, {len(packed)} packed files")
for note in notes:
    print("note: " + note)
for problem in problems[:60]:
    print("PROBLEM " + problem)
print(f"{len(problems)} problems")
sys.exit(1 if problems else 0)

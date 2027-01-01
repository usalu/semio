"""🧩️ Validate and publish the map, terrain and landing page to GitHub Pages."""
import filecmp
import hashlib
import json
import ntpath
import os
import pathlib
import re
import shutil
import signal
import sys
import tempfile
from html.parser import HTMLParser
from itertools import chain
from stat import S_ISDIR, S_ISREG
from unicodedata import normalize
from urllib.parse import unquote, urljoin, urlsplit

HERE = pathlib.Path(__file__).resolve().parent
ENTRY_POINTS = {pathlib.Path(name) for name in (
    "index.html", "404.html", "map/index.html", "terrain/index.html", "offline.js",
)}
PREVIOUS_ASSETS = pathlib.Path("🧾️previous-assets.json")
IMMUTABLE_ASSET = re.compile(r"assets/(?:entry|chunk|asset)-[A-Za-z0-9_-]{8}\.[a-z0-9]+")
UNUSED = ("🖼️assets/🖼️images", "🖼️assets/🌱️metabolism", "🖼️assets/🗺️tile-proxy", "🖼️assets/🏚️abbau-aufbau", "🖼️assets/🏗️builder", "🖼️assets/📦️packages", "🖼️assets/🔍️resolver", "🖼️assets/🌐️published-page")
FORBIDDEN = {
    "local path": rb"/(?:Users|home)/[\w.-]+/",
    "private address": rb"(?<![\w.-])(?:192\.168\.\d+\.\d+|100\.(?:6[4-9]|[7-9]\d|1[01]\d|12[0-7])\.\d+\.\d+):\d+",
    "private network name": rb"[\w-]+\.ts\.net\b",
    "token": rb"(?<![\w-])(?:sk-(?:ant-|proj-)?[A-Za-z0-9_]{32,}|gh[pousr]_[A-Za-z0-9]{36,})",
}

class PageReferences(HTMLParser):
    def __init__(self):
        super().__init__()
        self.urls = []

    def handle_starttag(self, tag, attributes):
        attributes = dict(attributes)
        key = {"a": "href", "link": "href", "script": "src", "img": "src"}.get(tag)
        if tag == "meta" and attributes.get("property") == "og:image":
            key = "content"
        if key and attributes.get(key):
            self.urls.append(attributes[key])


def missing_references(root, page):
    parser = PageReferences()
    parser.feed(page.read_text(encoding="utf-8"))
    route = "/" + page.relative_to(root).as_posix()
    for url in parser.urls:
        target = urlsplit(urljoin(route, url))
        if target.scheme not in ("", "http", "https") or target.netloc not in ("", "gis.semio-tech.com"):
            continue
        path = unquote(target.path).lstrip("/")
        candidate = root / path
        if not candidate.is_file() and not (candidate / "index.html").is_file():
            yield f"{route}: missing local reference {url}"


def protected(path):
    return any(part.casefold() == ".git" for part in path.parts) or path.as_posix().casefold() == "readme.md"


def check_path_length(path):
    if len(str(path).encode("utf-16-le")) // 2 > 256:
        raise SystemExit(f"Publication path exceeds 256 UTF-16 code units: {path}")


def check_portable_path(path, root, known):
    check_path_length(root / path)
    if any("\\" in part or ntpath.isreserved(part) for part in path.parts):
        raise SystemExit(f"Reserved Windows publication path: {path}")
    for prefix in (*reversed(path.parents[:-1]), path):
        key = tuple(normalize("NFC", part.casefold()) for part in prefix.parts)
        prior = known.setdefault(key, prefix)
        if prior.parts != prefix.parts:
            raise SystemExit(f"Publication paths differ only by case or normalization: {prior} and {prefix}")


def observe_bundle(root):
    """🔎 Capture regular build files and directories so a replacement cannot mix their bytes."""
    entries = {}
    for path in chain((root,), root.rglob("*")):
        if path.name == ".DS_Store":
            continue
        identity = publication_identity(path)
        if identity is None or not (S_ISDIR(identity[-1]) or S_ISREG(identity[-1])):
            raise OSError(f"Bundle changed or contains a non-regular path: {path}")
        entries[path] = identity
    return entries


def require_browser_payload(path, relative, receipt, payload=None):
    """🔏 Bind the bytes used by assembly to the native browser publication."""
    if receipt is None:
        return
    if payload is None:
        with path.open("rb") as file:
            actual = (os.fstat(file.fileno()).st_size, hashlib.file_digest(file, "sha256").hexdigest())
    else:
        actual = (len(payload), hashlib.sha256(payload).hexdigest())
    if receipt.get(relative) != actual:
        raise OSError(f"File differs from browser publication receipt: {path}")


def assemble(two, three, out, *, browser_receipts=None):
    PAGES = {
        "map": (two, "semio · Map", "Draw, edit, style and measure points, routes and regions on a world map in your browser. Import and export GeoJSON, Shapefile, GPX, KML, KMZ, WKT and CSV."),
        "terrain": (three, "semio · Terrain", "Sculpt, analyse and measure terrain in 3D in your browser: slope, aspect, hillshade, contours and elevation profiles."),
    }
    findings = []
    known = {}
    for path in ENTRY_POINTS | {pathlib.Path(name) for name in (".nojekyll", "CNAME", "preview")}:
        check_portable_path(path, out, known)
    snapshots = {source: observe_bundle(source) for source, _, _ in PAGES.values()}
    for name, (source, title, description) in PAGES.items():
        receipt = browser_receipts[source] if browser_receipts is not None else None
        for path, identity in sorted(snapshots[source].items()):
            if not S_ISREG(identity[-1]):
                continue
            relative = path.relative_to(source).as_posix()
            if relative == PREVIOUS_ASSETS.as_posix():
                raise SystemExit(f"A browser bundle uses the reserved release path: {relative}")
            if protected(pathlib.PurePosixPath(relative)) or relative in ("index.html", "404.html", "🌐️.html", ".semio-artifact.json") or relative.endswith((".cs", ".d.ts", ".map")) or relative.endswith("🧾️sources.json") or "/interfaces/" in relative or any(relative.startswith(prefix + "/") for prefix in UNUSED):
                continue
            if publication_identity(path) != identity:
                raise OSError(f"Bundle changed while assembling: {path}")
            check_portable_path(pathlib.Path(relative), out, known)
            target = out / relative
            if target.exists():
                if not filecmp.cmp(target, path, shallow=False):
                    findings.append(f"{relative}: the two bundles differ")
                require_browser_payload(target, relative, receipt)
                continue
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(path, target)
            require_browser_payload(target, relative, receipt)
        entry = source / "index.html"
        payload = entry.read_bytes()
        require_browser_payload(entry, "index.html", receipt, payload)
        page = payload.decode("utf8").replace("\r\n", "\n").replace("\r", "\n")
        page = re.sub(r'\s*<script type="module">import \{ injectIntoGlobalHook \}.*?</script>', "", page, flags=re.S)
        page = re.sub(r'(<link\b[^>]*\brel="icon"[^>]*\bhref=")\./', r'\1/', page)
        page, titles = re.subn(r"<title>.*?</title>", lambda _: f'<title>{title}</title>\n    <meta name="description" content="{description}" />\n    <meta name="semio-runtime-base" content="/" />\n    <meta property="og:title" content="{title}" />\n    <meta property="og:description" content="{description}" />\n    <meta property="og:image" content="https://gis.semio-tech.com/preview/{name}.jpg" />', page)
        if titles != 1 or "injectIntoGlobalHook" in page:
            sys.exit(f"{source}/index.html: unexpected page")
        (out / name).mkdir(parents=True, exist_ok=True)
        (out / name / "index.html").write_text(page, encoding="utf8")
    for source, snapshot in snapshots.items():
        if observe_bundle(source) != snapshot:
            raise OSError(f"Bundle changed while assembling: {source}")
    start = (HERE / "start/index.html").read_text(encoding="utf8")
    (out / "index.html").write_text(start, encoding="utf8")
    (out / "404.html").write_text(start, encoding="utf8")
    if (HERE / "start/preview").is_dir():
        shutil.copytree(HERE / "start/preview", out / "preview")
    (out / "🧾️packed.json").write_text(json.dumps({"schema": "semio.web.packed-files/v1", "files": []}) + "\n", encoding="utf8")
    paths = sorted("/" + path.relative_to(out).as_posix() for path in out.rglob("*") if path.is_file() and ".git" not in path.relative_to(out).parts and path.name not in ("README.md", "404.html"))
    paths += [path[: -len("index.html")] for path in paths if path.endswith("/index.html")]
    worker = (HERE / "start/offline.js").read_text(encoding="utf8")
    (out / "offline.js").write_text(worker.replace("new Set([])", "new Set(" + json.dumps(paths, ensure_ascii=False) + ")", 1), encoding="utf8")
    engines = [path for path in paths if path.startswith("/🔌️plugin-modules/") and (path.endswith(".gz.bin") or (out / path[1:]).stat().st_size < 5_000_000)]
    warmup = (HERE / "start/warm.js").read_text(encoding="utf-8")
    runtime = json.dumps(engines, ensure_ascii=False).replace("<", "\\u003c")
    fallback = (HERE / "start/no-script.html").read_text(encoding="utf-8")
    keep = fallback + "<script>\n" + warmup.replace("const runtime = [];", f"const runtime = {runtime};", 1) + "</script>\n</body>"
    for page in (out / name / "index.html" for name in PAGES):
        text = page.read_text(encoding="utf8")
        if text.count("</body>") != 1:
            sys.exit(f"{page}: unexpected end of page")
        page.write_text(text.replace("</body>", keep), encoding="utf8")
    (out / ".nojekyll").write_text("")
    (out / "CNAME").write_text("gis.semio-tech.com")
    files = [path for path in out.rglob("*") if path.is_file()]
    for path in files:
        relative = path.relative_to(out).as_posix()
        if path.stat().st_size > 100_000_000:
            findings.append(f"{relative}: over the 100 MB file limit of GitHub")
        data = path.read_bytes()
        findings += [f"{relative}: {label}" for label, pattern in FORBIDDEN.items() if re.search(pattern, data)]
    for page in ENTRY_POINTS - {pathlib.Path("offline.js")}:
        findings.extend(missing_references(out, out / page))
    largest = max(files, key=lambda path: path.stat().st_size)
    print(f"{len(files)} files, {sum(path.stat().st_size for path in files) / 1e6:.1f} MB, largest {largest.stat().st_size / 1e6:.1f} MB {largest.relative_to(out)}")
    print("\n".join(findings) or "clean")
    if findings:
        raise SystemExit(1)


def worker_files(destination):
    worker = destination / "offline.js"
    if worker.is_symlink() or not worker.is_file():
        return set()
    manifest = re.search(r"^const FILES = new Set\((\[.*\])\);$", worker.read_text(encoding="utf-8"), flags=re.M)
    if not manifest:
        return set()
    paths = (pathlib.PurePosixPath(url[1:]) for url in json.loads(manifest[1])
             if isinstance(url, str) and url.startswith("/") and not url.endswith("/"))
    return {pathlib.Path(*path.parts) for path in paths
            if path.parts and not path.is_absolute() and ".." not in path.parts
            and not any(":" in part or "\\" in part for part in path.parts) and not protected(path)}

def managed_files(destination):
    """🧾 Include the previous generation's immutable files in publication custody."""
    files = worker_files(destination)
    manifest = destination / PREVIOUS_ASSETS
    if manifest.is_symlink():
        raise SystemExit(f"Cannot trust previous asset manifest at {manifest}")
    if not manifest.is_file():
        return files
    paths = json.loads(manifest.read_bytes())
    if not isinstance(paths, list) or not all(isinstance(path, str) and IMMUTABLE_ASSET.fullmatch(path) for path in paths):
        raise SystemExit(f"Invalid previous asset manifest at {manifest}")
    return files | {PREVIOUS_ASSETS} | {pathlib.Path(path) for path in paths}


def retain_previous_assets(previous, staged):
    """📦 Keep one generation of immutable files available to older open pages."""
    directory = staged / "assets"
    if (previous / "assets").is_symlink() or directory.is_symlink():
        raise SystemExit("Cannot retain assets through a redirected asset folder")
    previous_routes = (previous, previous / "offline.js", previous / "assets")
    observed = {path: publication_identity(path) for path in previous_routes}
    old = {path for path in worker_files(previous) if IMMUTABLE_ASSET.fullmatch(path.as_posix())}
    new = {path for path in worker_files(staged) if IMMUTABLE_ASSET.fullmatch(path.as_posix())}
    known = {}
    for path in sorted(old | new):
        check_portable_path(path, staged, known)
    for path in old:
        source = previous / path
        identity = publication_identity(source)
        if identity is None or not S_ISREG(identity[-1]):
            raise SystemExit(f"Invalid immutable asset: {path}")
        observed[source] = identity
    carried = sorted(path.as_posix() for path in old - new)
    manifest = staged / PREVIOUS_ASSETS
    if carried and manifest.is_symlink():
        raise SystemExit(f"Cannot write through previous asset manifest at {manifest}")
    with tempfile.TemporaryDirectory(prefix="v-", dir=staged.parent) as temp:
        prepared = pathlib.Path(temp)
        copied = []
        targets = {path: publication_identity(path) for path in (staged, directory, staged / "offline.js", manifest)}
        for path in sorted(old):
            source, target = previous / path, staged / path
            if publication_identity(source) != observed[source]:
                raise OSError(f"Previous release changed while retaining: {source}")
            identity = targets[target] = publication_identity(target)
            if identity is not None:
                if not S_ISREG(identity[-1]):
                    raise SystemExit(f"Invalid immutable asset: {path}")
                if not filecmp.cmp(source, target, shallow=False):
                    raise SystemExit(f"Immutable asset bytes disagree: {path}")
                continue
            if path in new:
                raise SystemExit(f"An immutable asset is missing from the new release: {path}")
            copied_file = prepared / target.name
            shutil.copyfile(source, copied_file)
            if not filecmp.cmp(source, copied_file, shallow=False):
                raise OSError(f"Previous release changed while retaining: {source}")
            copied.append((copied_file, target))
        if any(publication_identity(path) != identity for path, identity in observed.items()):
            raise OSError(f"Previous release changed while retaining: {previous}")
        if any(publication_identity(path) != identity for path, identity in targets.items()):
            raise OSError(f"Staged release changed while retaining: {staged}")
        if copied:
            directory.mkdir(exist_ok=True)
            for source, target in copied:
                source.replace(target)
        if carried:
            record = prepared / PREVIOUS_ASSETS
            record.write_text(json.dumps(carried, ensure_ascii=False) + "\n", encoding="utf-8")
            record.replace(manifest)
    return len(carried)


def publication_identity(path):
    """🪪 Capture the file attributes used by checkout promotion and rollback."""
    try:
        stat = path.lstat()
    except FileNotFoundError:
        return None
    return (stat.st_dev, stat.st_ino, stat.st_size, stat.st_mtime_ns, stat.st_mode)


def publish(staged, destination, baseline=None):
    """🛟 Defer interrupt handling until the transaction has recorded its last change."""
    requested = None
    handlers = {}

    def cancel(signum, _frame):
        nonlocal requested
        requested = signum

    def check_cancelled():
        if requested is not None:
            raise InterruptedError(f"Publication cancelled by {signal.Signals(requested).name}")

    try:
        for signum in (signal.SIGINT, signal.SIGTERM):
            handlers[signum] = signal.signal(signum, cancel)
        publish_files(staged, destination, baseline, check_cancelled)
    finally:
        for signum, previous in handlers.items():
            signal.signal(signum, previous)


def publish_files(staged, destination, baseline, check_cancelled):
    files = {path.relative_to(staged) for path in staged.rglob("*") if path.is_file()}
    stale = managed_files(destination) - files
    for path in files | stale:
        check_path_length(destination / path)
        target = destination
        for parent in path.parts[:-1]:
            target /= parent
            if target.is_symlink() or (target.exists() and not target.is_dir()):
                raise SystemExit(f"Cannot publish through {target}")
        target /= path.name
        if target.is_symlink() or (target.exists() and not target.is_file()):
            raise SystemExit(f"Cannot publish over {target}")

    def install(source, target, expected, installed):
        target.parent.mkdir(parents=True, exist_ok=True)
        with tempfile.NamedTemporaryFile(prefix="p-", dir=target.parent, delete=False) as pending:
            temporary = pathlib.Path(pending.name)
        try:
            shutil.copy2(source, temporary)
            prepared = publication_identity(temporary)
            if publication_identity(target) != expected:
                raise OSError(f"Publication target changed: {target}")
            temporary.replace(target)
            installed(prepared)
        finally:
            temporary.unlink(missing_ok=True)

    def checkout_identity(path):
        current = publication_identity(destination / path)
        if baseline is not None and current != baseline.get(path):
            raise OSError(f"Publication target changed since verification: {destination / path}")
        return current

    check_cancelled()
    backup = pathlib.Path(tempfile.mkdtemp(prefix="r-", dir=staged.parent))
    changed = []
    retain = False
    try:
        for path in sorted(files, key=lambda path: (path in ENTRY_POINTS, path.name == "offline.js", path)):
            check_cancelled()
            source, target = staged / path, destination / path
            before = checkout_identity(path)
            if target.is_file() and filecmp.cmp(source, target, shallow=False):
                continue
            saved = backup / path
            if before is not None:
                saved.parent.mkdir(parents=True, exist_ok=True)
                shutil.copy2(target, saved)
                if publication_identity(target) != before:
                    raise OSError(f"Publication target changed: {target}")
            install(source, target, before, lambda published: changed.append((target, saved if before is not None else None, published)))

        for path in sorted(stale):
            check_cancelled()
            target = destination / path
            before = checkout_identity(path)
            if before is None:
                continue
            saved = backup / path
            saved.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(target, saved)
            if publication_identity(target) != before:
                raise OSError(f"Publication target changed: {target}")
            target.unlink()
            changed.append((target, saved, None))
        check_cancelled()
    except OSError as failure:
        errors = []
        for target, saved, published in reversed(changed):
            try:
                if publication_identity(target) != published:
                    raise OSError(f"Rollback conflict: {target}")
                if saved is None:
                    target.unlink()
                else:
                    install(saved, target, published, lambda _: None)
            except OSError as error:
                errors.append(error)
        if errors:
            retain = True
            raise ExceptionGroup("Publication failed and rollback was incomplete", [failure, *errors, OSError(f"Recovery backups: {backup}")])
        raise
    finally:
        if not retain:
            shutil.rmtree(backup)


def main(args, *, browser_receipts=None):
    if len(args) != 3:
        raise SystemExit("Usage: assemble.py <map bundle> <terrain bundle> <target>")
    check_path_length(pathlib.Path(os.path.abspath(args[2])))
    two, three, destination = (pathlib.Path(path).resolve() for path in args)
    for bundle in (two, three):
        if not (bundle / "index.html").is_file():
            raise SystemExit(f"Missing bundle entry point: {bundle / 'index.html'}")
        if bundle == destination or bundle in destination.parents or destination in bundle.parents:
            raise SystemExit(f"Bundle and destination overlap: {bundle}, {destination}")
    if destination in (HERE, *HERE.parents):
        raise SystemExit(f"Destination contains the assembly sources: {destination}")

    generated = HERE.parent / "🗑️generated" / "site"
    generated.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="p-", dir=generated) as directory:
        staged = pathlib.Path(directory)
        assemble(two, three, staged, browser_receipts=browser_receipts)
        publish(staged, destination)


if __name__ == "__main__":
    main(sys.argv[1:])

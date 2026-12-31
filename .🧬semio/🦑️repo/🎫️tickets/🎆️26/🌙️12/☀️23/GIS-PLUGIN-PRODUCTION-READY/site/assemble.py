"""🧩️ Validate and publish the map, terrain and landing page to GitHub Pages."""
import filecmp
import json
import ntpath
import os
import pathlib
import re
import shutil
import sys
import tempfile
from html.parser import HTMLParser
from unicodedata import normalize
from urllib.parse import unquote, urljoin, urlsplit

HERE = pathlib.Path(__file__).resolve().parent
ENTRY_POINTS = {pathlib.Path(name) for name in (
    "index.html", "404.html", "map/index.html", "terrain/index.html", "offline.js",
)}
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


def assemble(two, three, out):
    PAGES = {
        "map": (two, "semio · Map", "Draw, edit, style and measure points, routes and regions on a world map in your browser. Import and export GeoJSON, Shapefile, GPX, KML, KMZ, WKT and CSV."),
        "terrain": (three, "semio · Terrain", "Sculpt, analyse and measure terrain in 3D in your browser: slope, aspect, hillshade, contours and elevation profiles."),
    }
    findings = []
    known = {}
    for path in ENTRY_POINTS | {pathlib.Path(name) for name in (".nojekyll", "CNAME", "preview")}:
        check_portable_path(path, out, known)
    for name, (source, title, description) in PAGES.items():
        for path in sorted(path for path in source.rglob("*") if path.is_file() and path.name != ".DS_Store"):
            relative = path.relative_to(source).as_posix()
            if protected(pathlib.PurePosixPath(relative)) or relative in ("index.html", "404.html", "🌐️.html", ".semio-artifact.json") or relative.endswith((".cs", ".d.ts", ".map")) or relative.endswith("🧾️sources.json") or "/interfaces/" in relative or any(relative.startswith(prefix + "/") for prefix in UNUSED):
                continue
            check_portable_path(pathlib.Path(relative), out, known)
            target = out / relative
            if target.exists():
                if target.read_bytes() != path.read_bytes():
                    findings.append(f"{relative}: the two bundles differ")
                continue
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(path, target)
        page = (source / "index.html").read_text(encoding="utf8")
        page = re.sub(r'\s*<script type="module">import \{ injectIntoGlobalHook \}.*?</script>', "", page, flags=re.S)
        page = re.sub(r'(<link\b[^>]*\brel="icon"[^>]*\bhref=")\./', r'\1/', page)
        page, titles = re.subn(r"<title>.*?</title>", lambda _: f'<title>{title}</title>\n    <meta name="description" content="{description}" />\n    <meta name="semio-runtime-base" content="/" />\n    <meta property="og:title" content="{title}" />\n    <meta property="og:description" content="{description}" />\n    <meta property="og:image" content="https://gis.semio-tech.com/preview/{name}.jpg" />', page)
        if titles != 1 or "injectIntoGlobalHook" in page:
            sys.exit(f"{source}/index.html: unexpected page")
        (out / name).mkdir(parents=True, exist_ok=True)
        (out / name / "index.html").write_text(page, encoding="utf8")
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


def managed_files(destination):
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


def publish(staged, destination):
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

    def identity(path):
        try:
            stat = path.lstat()
        except FileNotFoundError:
            return None
        return (stat.st_dev, stat.st_ino, stat.st_size, stat.st_mtime_ns, stat.st_mode)

    def install(source, target, expected, installed):
        target.parent.mkdir(parents=True, exist_ok=True)
        with tempfile.NamedTemporaryFile(prefix="p-", dir=target.parent, delete=False) as pending:
            temporary = pathlib.Path(pending.name)
        try:
            shutil.copy2(source, temporary)
            prepared = identity(temporary)
            if identity(target) != expected:
                raise OSError(f"Publication target changed: {target}")
            temporary.replace(target)
            installed(prepared)
        finally:
            temporary.unlink(missing_ok=True)

    backup = pathlib.Path(tempfile.mkdtemp(prefix="r-", dir=staged.parent))
    changed = []
    retain = False
    try:
        for path in sorted(files, key=lambda path: (path in ENTRY_POINTS, path.name == "offline.js", path)):
            source, target = staged / path, destination / path
            if target.is_file() and filecmp.cmp(source, target, shallow=False):
                continue
            before = identity(target)
            saved = backup / path
            if before is not None:
                saved.parent.mkdir(parents=True, exist_ok=True)
                shutil.copy2(target, saved)
                if identity(target) != before:
                    raise OSError(f"Publication target changed: {target}")
            install(source, target, before, lambda published: changed.append((target, saved if before is not None else None, published)))

        for path in sorted(stale):
            target = destination / path
            before = identity(target)
            if before is None:
                continue
            saved = backup / path
            saved.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(target, saved)
            if identity(target) != before:
                raise OSError(f"Publication target changed: {target}")
            target.unlink()
            changed.append((target, saved, None))
    except OSError as failure:
        errors = []
        for target, saved, published in reversed(changed):
            try:
                if identity(target) != published:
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


def main(args):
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
        assemble(two, three, staged)
        publish(staged, destination)


if __name__ == "__main__":
    main(sys.argv[1:])

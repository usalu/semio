"""🧩️ Joins the bundles of the map and the terrain and the start page into the folder GitHub Pages serves, and checks it. Files both bundles share are stored once at the root. Keeps .git and README.md of the target. Usage: assemble.py <map bundle> <terrain bundle> <target>"""
import os, pathlib, re, shutil, sys
HERE = pathlib.Path(__file__).parent
two, three, out = (pathlib.Path(path).resolve() for path in sys.argv[1:4])
UNUSED = ("🖼️assets/🖼️images", "🖼️assets/🌱️metabolism", "🖼️assets/🗺️tile-proxy", "🖼️assets/🏚️abbau-aufbau", "🖼️assets/🏗️builder", "🖼️assets/📦️packages", "🖼️assets/🔍️resolver", "🖼️assets/🌐️published-page")
PAGES = {
    "map": (two, "semio · Map", "Draw, edit, style and measure points, routes and regions on a world map in your browser. Import and export GeoJSON, GPX, KML and CSV."),
    "terrain": (three, "semio · Terrain", "Sculpt, analyse and measure terrain in 3D in your browser: slope, aspect, hillshade, contours and elevation profiles."),
}
out.mkdir(parents=True, exist_ok=True)
for entry in out.iterdir():
    if entry.name not in (".git", "README.md"):
        shutil.rmtree(entry) if entry.is_dir() else entry.unlink()
findings = []
for name, (source, title, description) in PAGES.items():
    for path in sorted(path for path in source.rglob("*") if path.is_file() and path.name != ".DS_Store"):
        relative = path.relative_to(source).as_posix()
        if relative in ("index.html", "404.html", "🌐️.html") or relative.endswith((".d.ts", ".map")) or relative.endswith("🧾️sources.json") or "/interfaces/" in relative or any(relative.startswith(prefix + "/") for prefix in UNUSED):
            continue
        target = out / relative
        if target.exists():
            if target.read_bytes() != path.read_bytes():
                findings.append(f"{relative}: the two bundles differ")
            continue
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(path, target)
    page = (source / "index.html").read_text(encoding="utf8")
    page = re.sub(r'\s*<script type="module">import \{ injectIntoGlobalHook \}.*?</script>', "", page, flags=re.S)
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
(out / ".nojekyll").write_text("")
(out / "CNAME").write_text("gis.semio-tech.com")
FORBIDDEN = {
    "local path": rb"/(?:Users|home)/[\w.-]+/",
    "private address": rb"(?<![\w.-])(?:192\.168\.\d+\.\d+|100\.(?:6[4-9]|[7-9]\d|1[01]\d|12[0-7])\.\d+\.\d+):\d+",
    "private network name": rb"[\w-]+\.ts\.net\b",
    "token": rb"(?<![\w-])(?:sk-(?:ant-|proj-)?[A-Za-z0-9_]{32,}|gh[pousr]_[A-Za-z0-9]{36,})",
}
files = [path for path in out.rglob("*") if path.is_file() and ".git" not in path.relative_to(out).parts]
for path in files:
    relative = path.relative_to(out).as_posix()
    if path.stat().st_size > 100_000_000:
        findings.append(f"{relative}: over the 100 MB file limit of GitHub")
    data = path.read_bytes()
    findings += [f"{relative}: {label}: {match.group()[:80]!r}" for label, pattern in FORBIDDEN.items() if (match := re.search(pattern, data))]
largest = max(files, key=lambda path: path.stat().st_size)
print(f"{len(files)} files, {sum(path.stat().st_size for path in files) / 1e6:.1f} MB, largest {largest.stat().st_size / 1e6:.1f} MB {largest.relative_to(out)}")
print("\n".join(findings) or "clean")
sys.exit(1 if findings else 0)

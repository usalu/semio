"""📤️ Normalize a Shooting bundle into a fresh candidate for receipt-pinned Pages promotion."""
import hashlib, json, os, re, shutil, sys, urllib.parse
from pathlib import Path

site, target = sys.argv[1:3]
preview = next((word.split("=", 1)[1] for word in sys.argv[3:] if word.startswith("--preview=")), None)
address = "https://3d-to-2d.semio-tech.com/"
unused = ("🧾️sources.json", ".DS_Store")
title, description = "semio · 3D to 2D", "Turn 3D models into clean vector drawings in your browser. · Aus 3D-Modellen saubere Vektorzeichnungen, direkt im Browser."
site, target = str(Path(site).resolve(strict=True)), str(Path(target).absolute())
if not os.path.isdir(site) or Path(target).exists() or Path(target).is_symlink():
    sys.exit("The source must be a bundle and the candidate path must be new.")
protected = {".git", "cname", "readme.md", ".semio-site.json"}
files = []
for folder, folders, names in os.walk(site):
    if any((Path(folder) / name).is_symlink() for name in folders + names):
        sys.exit(f"The bundle contains a symbolic link under {folder}.")
    for name in names:
        source = os.path.join(folder, name)
        relative = Path(source).relative_to(site)
        if relative.parts[0].lower() in protected:
            sys.exit(f"The bundle contains a protected path {relative}.")
        if name not in unused and not name.endswith((".map", ".d.ts")):
            if not Path(source).is_file():
                sys.exit(f"The bundle contains a non-file path {relative}.")
            files.append(source)
code = "".join(open(path, encoding="utf8", errors="ignore").read() for path in files if path.endswith((".js", ".mjs", ".css", ".html", ".json")))
assets = os.path.join(site, "🖼️assets")
idle = []
for name in sorted(os.listdir(assets)):
    route = f"🖼️assets/{name}"
    if not any(spelling in code for spelling in (route, json.dumps(route)[1:-1], json.dumps(route)[1:-1].upper().replace("\\U", "\\u"), urllib.parse.quote(route))):
        idle.append(os.path.join(assets, name))
files = [path for path in files if not any(path == folder or path.startswith(folder + os.sep) for folder in idle)]
print("left out:", ", ".join(os.path.basename(folder) for folder in idle))
large = [path for path in files if os.path.getsize(path) > 100_000_000]
local = [path for path in files if path.endswith((".js", ".html", ".json", ".css")) and re.search(rb"/Users/[a-z]+/|/@fs/|https?://192\.168\.", open(path, "rb").read())]
if large or local:
    sys.exit("not published\ntoo large: %s\nlocal addresses: %s" % (large, local))
page = open(os.path.join(site, "index.html"), encoding="utf8").read()
page = re.sub(r'\s*<script type="module">import \{ injectIntoGlobalHook \}.*?</script>', "", page, flags=re.S)
meta = [f"<title>{title}</title>", f'<meta name="description" content="{description}" />', f'<link rel="canonical" href="{address}" />', '<meta property="og:type" content="website" />',
        f'<meta property="og:title" content="{title}" />', f'<meta property="og:description" content="{description}" />', f'<meta property="og:url" content="{address}" />']
if preview:
    meta += [f'<meta property="og:image" content="{address}preview.png" />', '<meta name="twitter:card" content="summary_large_image" />']
page = re.sub(r'<meta name="description"[^>]*>\n?', "", page)
page, titles = re.subn(r"<title>.*?</title>", lambda _: "\n    ".join(meta), page)
if titles != 1:
    sys.exit("the page has no single title")
paths = [Path(target), Path(target, "index.html"), Path(target, "404.html"),
         Path(target, ".nojekyll"), Path(target, ".semio-site.json")]
if preview:
    paths.append(Path(target, "preview.png"))
paths.extend(Path(target, os.path.relpath(source, site)) for source in files)
if any(len(str(path).encode("utf-16-le")) // 2 > 256 for path in paths):
    sys.exit("A candidate path exceeds the repository path limit.")
os.mkdir(target)
for source in files:
    destination = os.path.join(target, os.path.relpath(source, site))
    os.makedirs(os.path.dirname(destination), exist_ok=True)
    shutil.copyfile(source, destination)
for name in ("index.html", "404.html"):
    open(os.path.join(target, name), "w", encoding="utf8").write(page)
if preview:
    shutil.copyfile(preview, os.path.join(target, "preview.png"))
Path(target, ".nojekyll").write_bytes(b"")
records = []
for file in sorted(Path(target).rglob("*")):
    if file.is_file():
        with file.open("rb") as stream:
            digest = hashlib.file_digest(stream, "sha256").hexdigest()
        records.append({
            "path": file.relative_to(target).as_posix(),
            "bytes": file.stat().st_size,
            "sha256": digest,
        })
receipt = Path(target, ".semio-site.json")
receipt.write_text(json.dumps({"version": 1, "files": records}, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
print(f"{len(records)} files, {sum(row['bytes'] for row in records)} bytes")
print(f"Receipt SHA-256 {hashlib.sha256(receipt.read_bytes()).hexdigest()}")

"""📤️ Turns the bundled static site into the folder of 3d-to-2d.semio-tech.com: own title and description, CNAME, .nojekyll and 404 page, no development script, no asset folder that no code names. Fails before it changes anything when a file exceeds GitHub's 100 MB or the page carries local addresses. Keeps .git and README.md. Usage: python3 -I site-publish.py <site> <target> [--preview=<png>]"""
import json, os, re, shutil, sys, urllib.parse

site, target = sys.argv[1:3]
preview = next((word.split("=", 1)[1] for word in sys.argv[3:] if word.startswith("--preview=")), None)
address = "https://3d-to-2d.semio-tech.com/"
unused = ("🧾️sources.json", ".DS_Store")
title, description = "semio · 3D to 2D", "Turn 3D models into clean vector drawings in your browser. · Aus 3D-Modellen saubere Vektorzeichnungen, direkt im Browser."
if not os.path.isdir(os.path.join(target, ".git")):
    sys.exit("the target is not the site repository")
files = [os.path.join(folder, name) for folder, _, names in os.walk(site) for name in names if name not in unused and not name.endswith((".map", ".d.ts"))]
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
for name in os.listdir(target):
    if name not in (".git", "README.md"):
        path = os.path.join(target, name)
        shutil.rmtree(path) if os.path.isdir(path) and not os.path.islink(path) else os.remove(path)
for source in files:
    destination = os.path.join(target, os.path.relpath(source, site))
    os.makedirs(os.path.dirname(destination), exist_ok=True)
    shutil.copyfile(source, destination)
for name in ("index.html", "404.html"):
    open(os.path.join(target, name), "w", encoding="utf8").write(page)
if preview:
    shutil.copyfile(preview, os.path.join(target, "preview.png"))
open(os.path.join(target, "CNAME"), "w").write("3d-to-2d.semio-tech.com\n")
open(os.path.join(target, ".nojekyll"), "w").close()
sizes = sorted(((os.path.getsize(path), os.path.relpath(path, site)) for path in files), reverse=True)
print(f"{len(sizes)} files, {sum(size for size, _ in sizes) / 1e6:.1f} MB")
for size, path in sizes[:6]:
    print(f"  {size / 1e6:.1f} MB {path}")

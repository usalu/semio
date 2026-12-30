"""🌐️ Requests every file the site lists from the live address and compares status, content type and size: `live-files.py <pages folder> <base url>`."""
import concurrent.futures, json, os, sys, urllib.parse, urllib.request

folder, base = sys.argv[1], sys.argv[2].rstrip("/")
listing = json.load(open(f"{folder}/🔣️site.json"))["files"]
TYPES = {".js": "javascript", ".mjs": "javascript", ".css": "text/css", ".html": "text/html", ".json": "application/json", ".wasm": "application/wasm", ".svg": "image/svg", ".png": "image/png", ".woff2": "font/woff2", ".woff": "font/woff", ".ttf": "font/", ".ico": "image/"}


def check(row):
    path, size = row["path"], row["bytes"]
    request = urllib.request.Request(f"{base}/{urllib.parse.quote(path)}", method="HEAD", headers={"Accept-Encoding": "identity", "User-Agent": "site-check"})
    try:
        with urllib.request.urlopen(request, timeout=30) as response:
            kind, length = response.headers.get("content-type", ""), response.headers.get("content-length")
    except Exception as error:
        return f"FAIL {path}: {error}"
    wanted = TYPES.get(os.path.splitext(path)[1])
    if wanted and wanted not in kind:
        return f"TYPE {path}: {kind}"
    if length is not None and int(length) != size:
        return f"SIZE {path}: served {length}, listed {size}"
    return None


with concurrent.futures.ThreadPoolExecutor(8) as pool:
    problems = [p for p in pool.map(check, listing) if p]
print(len(listing), "listed,", len(problems), "problems")
print("\n".join(problems[:40]))
for path in ["", "index.html", "sw.js", "404.html", "CNAME", "%F0%9F%94%A3%EF%B8%8Fsite.json", "generation2d", "nothing/here", "README.md", ".nojekyll"]:
    request = urllib.request.Request(f"{base}/{path}", headers={"User-Agent": "site-check"})
    try:
        with urllib.request.urlopen(request, timeout=30) as response:
            body = response.read(200000)
            print(path or "/", response.status, response.headers.get("content-type"), len(body), "cache:", response.headers.get("cache-control"), "enc:", response.headers.get("content-encoding"))
    except urllib.error.HTTPError as error:
        print(path or "/", error.code, error.headers.get("content-type"), "own-404" if "procedural.semio-tech.com" in error.read().decode("utf-8", "replace") else "")
    except Exception as error:
        print(path or "/", "ERR", error)

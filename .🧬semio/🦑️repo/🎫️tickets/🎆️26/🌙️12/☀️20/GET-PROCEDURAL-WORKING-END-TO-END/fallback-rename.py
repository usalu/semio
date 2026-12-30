"""🏷️ Gives every script a bundle edit changed against the published folder a new content name, and every script that names one of
them, so no browser cache or service worker cache answers with the published bytes: `fallback-rename.py <published> <site>`."""
import base64, hashlib, os, re, sys, urllib.parse

published, site = sys.argv[1], sys.argv[2]
NAMED = re.compile(r"^(.*)-[A-Za-z0-9_-]{8}\.(js|css)$")


def read(path):
    with open(path, "rb") as handle:
        return handle.read()


texts = {}
for folder, _, names in os.walk(site):
    for name in names:
        if name.endswith((".js", ".mjs", ".css", ".html", ".json")):
            texts[os.path.relpath(os.path.join(folder, name), site)] = read(os.path.join(folder, name))
forms = lambda name: {name.encode(), urllib.parse.quote(name).encode()}
assets = {path: os.path.basename(path) for path in texts if path.startswith("assets/") and NAMED.match(os.path.basename(path))}
changed = {path for path in assets if not os.path.exists(os.path.join(published, path)) or read(os.path.join(published, path)) != texts[path]}
while True:
    more = {path for path in assets if path not in changed and any(form in texts[path] for other in changed for form in forms(assets[other]))}
    if not more:
        break
    changed |= more
salt = hashlib.sha256(b"".join(texts[path] for path in sorted(changed))).digest()
renamed = {}
for path in changed:
    stem, suffix = NAMED.match(assets[path]).groups()
    fresh = base64.urlsafe_b64encode(hashlib.sha256(salt + assets[path].encode()).digest()).decode()[:8]
    renamed[assets[path]] = f"{stem}-{fresh}.{suffix}"
for path, data in texts.items():
    after = data
    for old, new in renamed.items():
        after = after.replace(old.encode(), new.encode()).replace(urllib.parse.quote(old).encode(), urllib.parse.quote(new).encode())
    if after != data:
        with open(os.path.join(site, path), "wb") as handle:
            handle.write(after)
for path in changed:
    os.replace(os.path.join(site, path), os.path.join(site, "assets", renamed[assets[path]]))
for old, new in sorted(renamed.items()):
    print(f"{old} -> {new}")

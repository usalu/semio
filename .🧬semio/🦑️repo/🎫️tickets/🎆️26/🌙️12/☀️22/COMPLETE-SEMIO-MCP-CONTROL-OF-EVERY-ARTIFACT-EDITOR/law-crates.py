"""🗺️ Which test crate of the build copy holds each law of set-2-laws.json: the nearest Cargo.toml above the file that declares the
function, or, for a file mounted from outside a package, the manifests that mount it by path. Read only. python3 law-crates.py"""
import json, os, re, sys

ticket = os.path.dirname(os.path.abspath(__file__))
copy = os.path.abspath(os.path.join(ticket, *[os.pardir] * 7, '.cache/native-mcp/src'))
laws = json.load(open(os.path.join(ticket, 'set-2-laws.json'), encoding='utf-8'))
sources, manifests = {}, {}
for folder in ('🧰️framework', '🌎️hub'):
    for directory, names, files in os.walk(os.path.join(copy, folder)):
        names[:] = [name for name in names if name not in ('node_modules', 'target', '.cache', '.git')]
        for name in files:
            if name.endswith('.rs') or name == 'Cargo.toml':
                path = os.path.join(directory, name)
                (manifests if name == 'Cargo.toml' else sources)[path] = open(path, encoding='utf-8', errors='replace').read()
package = {path: found.group(1) for path, text in manifests.items() for found in [re.search(r'^name = "([^"]+)"', text, re.M)] if found}
mounts = {}
for path, text in sources.items():
    for target in re.findall(r'(?:#\s*\[\s*path\s*=\s*|include!\s*\(\s*)"([^"]+)"', text):
        mounts.setdefault(os.path.normpath(os.path.join(os.path.dirname(path), target)), set()).add(path)
for manifest, text in manifests.items():
    for target in re.findall(r'^path = "([^"]+\.rs)"', text, re.M):
        mounts.setdefault(os.path.normpath(os.path.join(os.path.dirname(manifest), target)), set()).add(manifest)


def holders(path, seen):
    if path in package:
        return {package[path]}
    if path in seen:
        return set()
    seen.add(path)
    if path in mounts:
        return set().union(*(holders(parent, seen) for parent in mounts[path]))
    directory = os.path.dirname(path)
    if os.path.basename(path) != '🦀️.rs' or True:
        for candidate in (os.path.join(directory, 'mod.rs'), os.path.join(os.path.dirname(directory), '🦀️.rs')):
            if candidate != path and candidate in sources:
                return holders(candidate, seen)
    return set()


wanted = {}
for law in laws:
    found = set()
    for path, text in sources.items():
        if re.search(r'(?:fn|mod) \w*%s\w*' % re.escape(law), text):
            found |= holders(path, set()) or {'?' + os.path.relpath(path, copy)}
    print(law, ' '.join(sorted(found)) or 'NOWHERE')

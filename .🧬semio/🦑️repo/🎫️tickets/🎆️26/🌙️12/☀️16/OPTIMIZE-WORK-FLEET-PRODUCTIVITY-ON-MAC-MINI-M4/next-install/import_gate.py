"""🔐️ Import closure gate for landings: given the files a landing would write (path → bytes) over a tree, finds every relative import of a TypeScript/JavaScript module in the set that would not resolve after the landing, and every named import its target would not export (a `.mjs` also exports what its `.d.mts` declares). `close_over` pulls missing modules and missing exporters from a worker when the worker's version is new there or a pure superset of the tree's version; what stays open holds its importers.
@see /private/tmp/claude-501/s/987926394926/scratchpad/next-install/tests/import_gate_test.py"""
import os, re
CODE = ('.ts', '.mts', '.mjs', '.js', '.tsx')
IMP = re.compile(r'(?:import|export)\s*(?:type\s+)?(\{[^}]*\}|\*\s+as\s+\w+|\w+(?:\s*,\s*\{[^}]*\})?)?\s*from\s*["\'](\.[^"\']+)["\']', re.S)
BARE = re.compile(r'(?:import\s*|import\(\s*)["\'](\.[^"\']+)["\']')
DECL = re.compile(r'export\s+(?:declare\s+)?(?:default\s+)?(?:async\s+)?(?:function\*?|const|let|var|class|type|interface|enum|abstract\s+class)\s+([A-Za-z_$][\w$]*)')
LIST = re.compile(r'export\s*(?:type\s+)?\{([^}]*)\}')
STAR = re.compile(r'export\s*\*\s*from\s*["\'](\.[^"\']+)["\']')

def _read(root, overlay, path):
    if path in overlay: return overlay[path]
    p = os.path.join(root, path)
    return open(p, 'rb').read() if os.path.isfile(p) else None

def _exports(root, overlay, path, seen):
    if path in seen: return set(), False
    seen.add(path); names, open_star = set(), False
    for src in [s for s in (_read(root, overlay, path), _read(root, overlay, path[:-4] + '.d.mts') if path.endswith('.mjs') else None) if s is not None]:
        text = src.decode(errors='replace'); names |= set(DECL.findall(text))
        for body in LIST.findall(text): names |= {p.strip().removeprefix('type ').split(' as ')[-1].strip() for p in body.split(',') if p.strip()}
        if re.search(r'export\s+default\b', text): names.add('default')
        for rel in STAR.findall(text):
            t = os.path.normpath(os.path.join(os.path.dirname(path), rel))
            if _read(root, overlay, t) is None: open_star = True; continue
            sub, s = _exports(root, overlay, t, seen); names |= sub; open_star = open_star or s
    return names, open_star

def gaps(root, overlay):
    """🕳️ Returns (importer, target, missing export or None) for every import of the overlay's code files that would not hold after landing."""
    out = []
    for path, data in overlay.items():
        if not path.endswith(CODE) or data is None: continue
        text, d = data.decode(errors='replace'), os.path.dirname(path)
        for spec, rel in IMP.findall(text):
            t = os.path.normpath(os.path.join(d, rel))
            if _read(root, overlay, t) is None: out.append((path, t, None)); continue
            if not t.endswith(CODE) or '{' not in spec: continue
            have, open_star = _exports(root, overlay, t, set())
            for w in [p.strip().removeprefix('type ').split(' as ')[0].strip() for p in spec[spec.index('{') + 1:spec.rindex('}')].split(',') if p.strip()]:
                if w not in have and not open_star: out.append((path, t, w))
        for rel in BARE.findall(text):
            t = os.path.normpath(os.path.join(d, rel))
            if _read(root, overlay, t) is None: out.append((path, t, None))
    return sorted(set(out))

def new_gaps(root, overlay):
    """🆕️ The gaps the landing would add: those of the overlay minus those its paths already have in the tree today."""
    today = {p: _read(root, {}, p) for p in overlay if _read(root, {}, p) is not None}
    return sorted(set(gaps(root, overlay)) - set(gaps(root, today)))

def close_over(root, overlay, fetch, limit=200):
    """🧲️ Adds to the overlay every missing module or exporter that `fetch(path)` (the worker's bytes or None) can supply as a new file or as a pure superset of the tree's lines; returns (added paths, remaining gaps)."""
    added = []
    for _ in range(limit):
        open_gaps = new_gaps(root, overlay); progress = False
        for importer, target, name in open_gaps:
            if target in overlay: continue
            new = fetch(target)
            if new is None: continue
            old = _read(root, {}, target)
            if old is not None and not set(old.decode(errors='replace').splitlines()) <= set(new.decode(errors='replace').splitlines()): continue
            overlay[target] = new; added.append(target); progress = True
        if not progress: return added, open_gaps
    return added, new_gaps(root, overlay)

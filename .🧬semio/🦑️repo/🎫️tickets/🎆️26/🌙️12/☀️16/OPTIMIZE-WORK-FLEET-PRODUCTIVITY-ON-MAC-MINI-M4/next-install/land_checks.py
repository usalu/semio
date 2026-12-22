"""🔎️ Read-only pre-landing checks for a manifest of {path, base, new, source} rows over a tree: base drift, new imports that would not resolve (import_gate), and source bytes that do not match their new sha. Never writes; shared by check-ours.py and land-ours.py.
@see ./import_gate.py
@see ./tests/no_dry_writes_test.py"""
import hashlib, os
import import_gate

def sha(p):
    try: return hashlib.sha256(open(p, 'rb').read()).hexdigest()
    except OSError: return None

def _same(actual, wanted):
    return (actual or None) == (wanted or None) or bool(actual and wanted and actual.startswith(wanted[:12]))

def problems(man, root):
    """🧾️ Every reason the manifest must not land on root: (kind, path, detail); empty when it may land."""
    out = [('drift', r['path'], sha(os.path.join(root, r['path']))) for r in man if not _same(sha(os.path.join(root, r['path'])), r['base'])]
    out += [('source', r['path'], sha(r['source'])) for r in man if r.get('new') and not _same(sha(r['source']), r['new'])]
    if not out: out += [('import', i, (n or 'module missing') + ' <- ' + t) for i, t, n in import_gate.new_gaps(root, {r['path']: (open(r['source'], 'rb').read() if r.get('new') else None) for r in man})]
    return out

"""🕳️ Lists files named by #[path], include!, include_str!, include_bytes!, Cargo path entries and relative TypeScript imports in the live tree that do not exist. python3 missing-mounts.py [root…]"""
import os, re, subprocess, sys
os.chdir(os.environ.get('CHECK_TREE', '/Users/ueli/Documents/semio'))
roots = sys.argv[1:] or ['✏️s', '🌎️hub', '🧰️framework']
skip = {'node_modules', 'target', '🤖️generated', '🗑️generated', 'dist', '.cache', '.git'}
mount = re.compile(r'^\s*#\[path\s*=\s*"([^"]+)"\]\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?mod\s+\w+\s*(;|\{)', re.M)
include = re.compile(r'include(?:_str|_bytes)?!\(\s*"([^"]+)"\s*\)')
cargo = re.compile(r'\bpath\s*=\s*"([^"]+)"')
imports = re.compile(r'''(?:^\s*(?:import|export)\b[^'"\n;]*?from\s*|^\s*import\s*|\bimport\(\s*)['"](\.{1,2}/[^'"]+)['"]''', re.M)
count = 0
def inline(text):
    """🧅️ True where a #[path] sits inside an inline module, whose base folder differs."""
    depth, out = 0, {}
    for number, line in enumerate(text.split('\n')):
        out[number] = depth; code = re.sub(r'"(?:\\.|[^"\\])*"|//.*', '', line); depth += code.count('{') - code.count('}')
    return out
for root in roots:
    for folder, names, files in os.walk(root):
        names[:] = [n for n in names if n not in skip]
        for f in files:
            if not f.endswith(('.rs', '.ts', '.tsx', 'Cargo.toml')): continue
            p = f'{folder}/{f}'
            try: text = open(p, encoding='utf8').read()
            except (OSError, UnicodeDecodeError): print('unreadable', p, sep='\t'); continue
            targets = []
            if f.endswith('.rs'):
                targets = [(m.group(1), m.start()) for m in mount.finditer(text) if m.group(2) == ';'] + [(m.group(1), None) for m in include.finditer(text)]
                nested = inline(text) if any(a is not None for _, a in targets) else {}
            elif f == 'Cargo.toml': targets = [(m.group(1), None) for m in cargo.finditer(text)]
            else: targets = [(m.group(1), None) for m in imports.finditer(text)]
            for target, at in targets:
                base = os.path.normpath(os.path.join(folder, target.split('?')[0]))
                if any(os.path.exists(base + e) for e in ('', '.ts', '.tsx', '/index.ts')): continue
                if f.endswith(('.ts', '.tsx')) and base.endswith('.js') and os.path.exists(base[:-3] + '.ts'): continue
                note = 'nested' if at is not None and nested[text.count('\n', 0, at) + 1] else ''
                count += 1; print(note or 'missing', base, p, sep='\t')
print(count, 'missing', file=sys.stderr)

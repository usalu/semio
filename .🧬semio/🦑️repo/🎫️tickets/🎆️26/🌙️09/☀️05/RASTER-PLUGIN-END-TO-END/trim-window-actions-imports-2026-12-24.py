"""✂️ Drops the imports and dependencies of shell-window-actions that moved with the split: python3 trim-window-actions-imports-2026-12-24.py <root>."""
import json, os, re, sys

root = sys.argv[1]
engine = '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine'
directory = engine + '/🎯️targets/🧊️wgpu/🪝️shell-window-actions'
staging = engine + '/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging'
read = lambda p: open(os.path.join(root, p), encoding='utf-8').read()

def write(path, text):
    with open(os.path.join(root, path), 'w', encoding='utf-8') as handle:
        handle.write(text)

lib_path = directory + '/🦀️.rs'
lib = read(lib_path)
moved = ''
for folder in ['📥️host-intake', '🛂️document-policy', '🫀️settle']:
    for child in os.listdir(os.path.join(root, staging, folder)):
        moved += read(f'{staging}/{folder}/{child}/🦀️.rs')

def remaining(text):
    body = text
    for relative in re.findall(r'#\[path = "([^"]+)"\]', text):
        path = os.path.normpath(os.path.join(directory, relative))
        source = read(path)
        body += source
        for child in re.findall(r'#\[path = "([^"]+)"\]', source):
            body += read(os.path.join(os.path.dirname(path), child))
    code = '\n'.join(line for line in body.split('\n') if not line.lstrip().startswith('//'))
    return re.sub(r'^\s*(pub )?use [^;]+;', '', code, flags=re.M)

code = remaining(lib)
dead = lambda name: re.search(r'(?<![\w:])' + name + r'\b', moved) and not re.search(r'(?<![\w:])' + name + r'\b', code)

def trim(match):
    statement, prefix, group, single = match.group(0), match.group(2), match.group(3), match.group(4)
    if single is not None:
        return '' if dead(single) else statement
    names = [n.strip() for n in group.split(',') if n.strip()]
    kept = [n for n in names if not dead(n)]
    if kept == names:
        return statement
    if not kept:
        return ''
    inner = kept[0] if len(kept) == 1 else '{' + ', '.join(kept) + '}'
    return f'{match.group(1) or ""}use {prefix}::{inner};\n'

lib = re.sub(r'^(#\[cfg[^\n]*\]\n)?use ([\w:]+?)::(?:\{([^}]*)\}|(\w+));\n', trim, lib, flags=re.M)
write(lib_path, lib)

manifest_path = directory + '/📦️packages/🦀️rust/Cargo.toml'
manifest = read(manifest_path)
named = remaining(lib) + '\n'.join(re.findall(r'^\s*(?:pub )?use [^;]+;', lib, re.M))
for dependency in ['semio-renderer-wgpu-engine-registry', 'semio-renderer-wgpu-engine-text', 'serde', 'semio-ui-wgpu-input']:
    if not re.search(r'\b' + dependency.replace('-', '_') + r'::', named):
        manifest = re.sub(r'^' + dependency + r' = .*\n', '', manifest, flags=re.M)
        print('dropped dependency', dependency)
        if dependency == 'serde':
            lock = read('🔒️dependencies.json')
            block = re.search(r'("name": "serde",\n\s*"version": "[^"]+",.*?"users": \[)(.*?)(\n\s*\])', lock, re.S)
            entry = f'"{directory}/📦️packages/🦀️rust/Cargo.toml"'
            users = re.sub(r'\n\s*' + re.escape(entry) + ',?', '', block.group(2)).rstrip(',')
            lock = lock[:block.start(2)] + users + lock[block.end(2):]
            json.loads(lock)
            write('🔒️dependencies.json', lock)
write(manifest_path, manifest)
print(lib[lib.index('use semio_renderer'):lib.index('#[path')])

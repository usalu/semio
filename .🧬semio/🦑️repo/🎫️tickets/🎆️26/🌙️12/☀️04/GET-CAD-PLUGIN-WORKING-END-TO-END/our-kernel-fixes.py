#!/usr/bin/env python3
"""🧭️ Says whether our geometry kernel changes still exist in compiled files, after another worker moved the code. Usage (repo root): python3 -I our-kernel-fixes.py [--quiet]"""
import collections, json, os, re, subprocess, sys

KERNEL = '🧰️framework/🔨️modules/🧊️3d'
OURS = '/Users/ueli/.l/3f08/st-agent-581eb8/'
START = 'a654c062'
quiet = '--quiet' in sys.argv


def lines(text):
    return {x.strip() for x in text.split('\n') if len(x.strip()) > 14 and not x.strip().startswith(('//', 'use ', 'pub use '))}


def follow(lib, seen):
    queue = [lib]
    while queue:
        file = queue.pop()
        if file in seen or not os.path.isfile(file):
            continue
        seen.add(file)
        if file.endswith('.rs'):
            queue += [os.path.normpath(os.path.join(os.path.dirname(file), x)) for x in re.findall(r'#\[path\s*=\s*"([^"]+)"\]', open(file, errors='replace').read())]


where, compiled, crates = collections.defaultdict(set), set(), set()
for folder, _, files in os.walk(KERNEL):
    for name in files:
        if name.endswith(('.rs', '.json', '.ts')):
            for line in lines(open(os.path.join(folder, name), errors='replace').read()):
                where[line].add(os.path.join(folder, name))
    if 'Cargo.toml' in files:
        text = open(os.path.join(folder, 'Cargo.toml'), errors='replace').read()
        crates.add(re.search(r'^name\s*=\s*"([^"]+)"', text, re.M)[1])
        section = re.search(r'^\[lib\]\s*$(.*?)(?=^\[|\Z)', text, re.M | re.S)
        path = re.search(r'^path\s*=\s*"([^"]+)"', section[1] if section else '', re.M)
        follow(os.path.normpath(os.path.join(folder, path[1] if path else 'src/lib.rs')), compiled)
wanted = set()
for file in compiled:
    if file.endswith('.rs'):
        wanted |= {x.replace('_', '-') for x in re.findall(r'\bsemio_framework_3d_brep\w*', open(file, errors='replace').read())}
absent = sorted(x for x in wanted if x not in crates and 'test' not in x)
bad = 0
for path in json.load(open(os.path.expanduser('~/.cache/semio-cad-ours/index.json'))):
    if not path.startswith(KERNEL) or not path.endswith('.rs') or not os.path.isfile(OURS + path):
        continue
    base = subprocess.run(['git', '--no-optional-locks', 'show', f'{START}:{path}'], capture_output=True).stdout.decode(errors='replace')
    mine = lines(open(OURS + path, errors='replace').read()) - lines(base)
    lost = [x for x in mine if not where.get(x, set()) & compiled]
    if lost:
        bad += len(lost)
        if not quiet:
            print(f'{len(lost)} of {len(mine)} of our lines not compiled', path[len(KERNEL):])
print('crates still missing:', ', '.join(absent) or 'none', '| our lines not compiled:', bad)

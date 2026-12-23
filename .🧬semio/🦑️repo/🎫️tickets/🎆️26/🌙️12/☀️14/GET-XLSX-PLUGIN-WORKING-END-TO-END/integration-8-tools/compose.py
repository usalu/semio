"""Puts integration-7, the mutations split and the base split into one stage. Usage: compose.py <integration-7> <work> <stage>"""
import glob, hashlib, json, os, re, shutil, sys

I7, W, S = sys.argv[1:4]
R = os.getcwd()
X = '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx'
POLICY = '🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json'
old = json.load(open(I7 + '/stage.json', encoding='utf-8'))
M, P = W + '/mutations', W + '/split'
REG = json.load(open(P + '/registration.json', encoding='utf-8'))
REMOVE = json.load(open(P + '/removals.json', encoding='utf-8'))

def files(top):
    return {os.path.relpath(os.path.join(d, n), top) for d, _, names in os.walk(top) for n in names if n != '.DS_Store'}

shutil.copytree(W + '/input', S + '/tree')
shutil.copytree(P + '/tree', S + '/tree', dirs_exist_ok=True)

def source(path):
    staged = f'{S}/tree/{path}'
    return staged if os.path.exists(staged) else path

def edit(path, change):
    text = open(source(path), encoding='utf-8', newline='').read()
    crlf = '\r\n' in text
    new = change(text.replace('\r\n', '\n'))
    os.makedirs(os.path.dirname(f'{S}/tree/{path}'), exist_ok=True)
    open(f'{S}/tree/{path}', 'w', encoding='utf-8', newline='').write(new.replace('\n', '\r\n') if crlf else new)

def members(text):
    new = {p[len(f'{S}/tree/{X}/'):-len('/Cargo.toml')] for p in glob.glob(f'{S}/tree/{X}/**/Cargo.toml', recursive=True) if not os.path.exists(p[len(S) + 6:])}
    lines = text.split('\n')
    a = lines.index('members = [') + 1
    b = lines.index(']', a)
    have = {l.strip().strip(',').strip('"') for l in lines[a:b]}
    lines[a:b] = ['    "%s",' % m for m in sorted(have | new)]
    return '\n'.join(lines)

edit(X + '/Cargo.toml', members)
for manifest, (deps, dev) in REG.items():
    def add(text, deps=deps, dev=dev):
        for header, rows in (('[dependencies]', deps), ('[dev-dependencies]', dev)):
            if rows:
                if header + '\n' not in text:
                    text += '\n' + header + '\n'
                text = text.replace(header + '\n', header + '\n' + ''.join(r + '\n' for r in rows), 1)
        return text
    edit(manifest, add)
for manifest, rows in REMOVE.items():
    def drop(text, rows=rows):
        head, sep, tail = text.partition('[dev-dependencies]\n')
        moved = []
        for name in rows['drop'] + rows['toDev']:
            found = re.search(r'(?m)^%s = .*\n' % re.escape(name), head)
            head = head[:found.start()] + head[found.end():]
            if name in rows['toDev']:
                moved.append(found.group(0))
        return head + sep + ''.join(moved) + tail
    edit(manifest, drop)

def unlimit(text):
    for package in ('semio-s-artifact-stdio-xlsx-base-mutations', 'semio-s-artifact-stdio-xlsx-base-vocabulary'):
        at = text.index(f'"packageName": "{package}"')
        start = text.rindex('\n', 0, text.rindex('{', 0, at)) + 1
        depth, i = 0, text.index('{', start)
        while True:
            depth += {'{': 1, '}': -1}.get(text[i], 0)
            if depth == 0:
                break
            i += 1
        end = i + 1
        if text[end] == ',':
            text = text[:start] + text[text.index('\n', end) + 1:]
        else:
            text = text[:start].rstrip().rstrip(',') + text[end:]
    json.loads(text)
    return text

edit(POLICY, unlimit)

bases = {}
os.makedirs(S + '/base', exist_ok=True)

def keep(path, origin):
    target = f'{S}/base/{path}'
    os.makedirs(os.path.dirname(target), exist_ok=True)
    shutil.copyfile(origin, target)
    bases[path] = hashlib.sha256(open(target, 'rb').read()).hexdigest()

carried = files(I7 + '/tree')
deletes = set(old['deletes'])
for path in sorted(files(S + '/tree') | set(old['bases'])):
    if path in old['bases']:
        if old['bases'][path] is None:
            bases[path] = None
        else:
            keep(path, f'{I7}/base/{path}')
        continue
    if path in carried:
        origin = path
    else:
        origin = next((p for p in (f'{M}/base/{path}', f'{P}/base/{path}', path) if os.path.exists(p)), path)
    if os.path.exists(path) and os.path.exists(origin):
        keep(path, origin)
    else:
        bases[path] = None
json.dump({'version': 1, 'id': 'integration-8', 'lane': old['lane'], 'title': 'integration-7 with the XLSX base, mutations and vocabulary crates split', 'bases': bases, 'deletes': sorted(deletes)}, open(S + '/stage.json', 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
print('stage files', len(files(S + '/tree')), 'bases', len(bases), 'deletes', len(deletes))

# Lists identifiers of the new crate (and of the old crate's uses of moved items) that no import or definition covers.
import os, re, glob
W = os.path.dirname(os.path.abspath(__file__))
REPO = '/Users/ueli/Documents/semio'
E = '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine'
def read(p):
    f = os.path.join(W, 'tree', p)
    return open(f if os.path.exists(f) else os.path.join(REPO, p)).read()
def strip(s):
    s = re.sub(r'//[^\n]*', '', s)
    return re.sub(r'"(?:\\.|[^"\\])*"', '""', s)
def crate(rootp):
    root = read(rootp)
    files, stack = [], [os.path.normpath(os.path.join(os.path.dirname(rootp), m)) for m in re.findall(r'#\[path = "(\.\./[^"]+)"\]', root)]
    while stack:
        p = stack.pop(); files.append(p)
        stack += [os.path.normpath(os.path.join(os.path.dirname(p), c)) for c in re.findall(r'#\[path = "([^"]+)"\]', read(p))]
    return root, files
root, files = crate(E + '/🎯️targets/🧊️wgpu/🎇️shell-activation/🦀️.rs')
allsrc = '\n'.join(strip(read(p)) for p in files)
imported = set()
for text in [root] + [read(p) for p in files]:
    for m in re.finditer(r'^use ([^;]+);', text, re.M):
        imported |= set(re.findall(r'(\w+)(?=\s*[,}]|\s*$)', m[1]))
defined = set(re.findall(r'\b(?:fn|struct|enum|const|static|type|trait|mod)\s+(\w+)', allsrc))
prelude = set('Some None Ok Err Result Option String Vec Box Default Self Clone Copy Send Sync ToString ToOwned Into From Iterator ShellInput'.split())
for p in files:
    s = re.sub(r'^\s*use [^;]+;', '', strip(read(p)), flags=re.M)
    used = set()
    for m in re.finditer(r'(?<![\w.:\'])([A-Z]\w*|[a-z_]\w*(?=\s*\())', s):
        used.add(m[1])
    for m in re.finditer(r'(?<![\w.:\'])([a-z_]\w*)::', s):
        if not m[1].startswith(('semio', 'ui_', 'std', 'serde')): used.add('path:' + m[1])
    miss = sorted(u for u in used - imported - defined - prelude if u not in ('if','for','while','match','return','let','fn','impl','filter','move') and len(u) > 1)
    print(p.split('/')[-2], 'UNRESOLVED:', miss)
    print('   self.method calls not defined here:', sorted(set(re.findall(r'\bself\.(\w+)\(', s)) - defined))
    print('   self fields:', sorted(set(re.findall(r'\bself\.(\w+)\b(?!\()', s))))
print('unused root imports:', [n for n in re.findall(r'(\w+)(?=\s*[,}]|;)', '\n'.join(l for l in root.split('\n') if l.startswith('use '))) if not re.search(r'\b%s\b' % n, allsrc)])
oroot, ofiles = crate(E + '/🎯️targets/🧊️wgpu/🖐️shell-pointer/🦀️.rs')
moved = set(re.findall(r'\b(?:fn|struct|const)\s+(\w+)', allsrc))
for p in ofiles:
    s = strip(read(p))
    for n in moved - {'of'}:
        for m in re.finditer(r'[^\n]*(?<!fn )\b%s\b[^\n]*' % n, s):
            if not n.startswith('as_') and 'as_activation()' not in m[0]: print('  old use', p.split('/')[-2], n, '|', m[0].strip()[:100])
print('old files', len(ofiles), 'new files', len(files))

exec(open('/private/tmp/claude-501/s/738254330466/scratchpad/split-mutations/tools/visibility.py').read().split('for crate, ds in folders.items():\n    outside')[0])
import collections
def mod(d): return re.sub(r'^[^a-z]+', '', d).replace('-', '_')
modules = {mod(d): (c, d) for c, ds in folders.items() for d in ds}
for r, t in texts.items():
    mine = owner(r)
    used = []
    for name, rest in re.findall(r'\b(\w+)::(\{[^}]*\}|\w+(?:::\w+)*)', t):
        if name in modules and modules[name][0] != mine:
            used.append((name, rest))
    for m, inner in re.findall(r'\b(\w+)::\{((?:[^{}]|\{[^{}]*\})*)\}', t):
        pass
    for name, rest in used:
        c, d = modules[name]
        source = '\n'.join(texts[x] for x in texts if x.split('/')[0] == d and '🧪️tests' not in x)
        for ident in re.findall(r'\w+', rest):
            if ident == 'self': continue
            decl = re.findall(rf'(?m)^\s*((?:pub(?:\([^)]*\))? )?)(?:const |unsafe )?(?:fn|struct|enum|const|static|type|mod|trait) {ident}\b', source)
            if decl and not any(x.startswith('pub ') for x in decl):
                print(f'{r}: {name}::{ident} is private ({c})')

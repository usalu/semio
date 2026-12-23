import os, re, sys
exec(open('/private/tmp/claude-501/s/738254330466/scratchpad/split-mutations/tools/rewrite.py').read().split('def split_top')[0].replace("OUT, TREES = sys.argv[1], sys.argv[2:]", "OUT, TREES = '', ['/private/tmp/claude-501/s/738254330466/scratchpad/split-mutations/combined/tree']"))
src = open(S + '/tools/rewrite.py').read()
exec(src[src.index('def closure(lib):'):src.index('crates = {}')])
manifests = {}
for m in listing(X, 'Cargo.toml'):
    t = read(m)
    n = re.search(r'(?m)^name = "([^"]+)"', t)
    if n and '[package]' in t:
        manifests[n.group(1).replace('-', '_')] = (m, t)
def section(t, name):
    m = re.search(rf'(?ms)^\[{name}\]\n(.*?)(?=^\[|\Z)', t)
    return {k.replace('-', '_') for k in re.findall(r'(?m)^([\w-]+) *=', m.group(1))} if m else set()
graph = {n: section(t, 'dependencies') for n, (m, t) in manifests.items()}
def cycle(node, path, done):
    if node in path:
        return path[path.index(node):] + [node]
    if node in done or node not in graph:
        return None
    done.add(node)
    for d in graph[node]:
        found = cycle(d, path + [node], done)
        if found:
            return found
done = set()
for n in graph:
    c = cycle(n, [], done)
    if c:
        print('CYCLE', c)
for name, (m, t) in manifests.items():
    package = os.path.dirname(m)
    lib = re.search(r'(?ms)^\[lib\]\n.*?^path = "([^"]+)"', t)
    body = ''.join(re.sub(r'(?m)^\s*//.*$', '', read(p)) for p in closure(os.path.normpath(os.path.join(package, lib.group(1) if lib else 'src/lib.rs'))))
    body = re.sub(r'(?ms)#\[cfg\(test\)\]\s*(use [^;]+;)', '', body)
    used = set(re.findall(r'\b(semio_[a-z0-9_]+)::', body)) | set(re.findall(r'extern crate (semio_\w+)', body))
    missing = used - graph[name] - {name}
    if missing:
        print('MISSING', name.replace('semio_s_artifact_stdio_', ''), sorted(missing))

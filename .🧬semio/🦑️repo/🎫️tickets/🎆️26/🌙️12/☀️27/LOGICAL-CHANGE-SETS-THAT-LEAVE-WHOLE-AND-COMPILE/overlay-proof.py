"""Read-only: while cargo compiles, compare by sha256 (a) every file of the stage with the overlay and (b) every .rs/.toml/.json of the packages being built, outside the stage, with live."""
import hashlib, os, re, sys, time, json
stage, log, out = os.path.expanduser(sys.argv[1]), sys.argv[2], sys.argv[3]
live = '/Users/ueli/Documents/semio'
sha = lambda p: hashlib.sha256(open(p, 'rb').read()).hexdigest() if os.path.isfile(p) else None
tree = stage + '/tree'
staged = {os.path.relpath(os.path.join(r, f), tree) for r, _, fs in os.walk(tree) for f in fs}
def check(label):
    text = open(log, encoding='utf8', errors='replace').read()
    overlay = re.search(r'overlay (/\S+) \(', text).group(1)
    packages = sorted(set(re.findall(r'Compiling \S+ v\S+ \(' + re.escape(overlay) + r'/([^)]*)\)', text)))
    a = [rel for rel in staged if sha(os.path.join(overlay, rel)) != sha(os.path.join(tree, rel))]
    seen, b = set(), []
    for package in packages:
        module = package.split('/📦️packages')[0]
        for r, dirs, fs in os.walk(os.path.join(live, module)):
            dirs[:] = [d for d in dirs if d not in ('node_modules', '.cache', 'target')]
            for f in fs:
                rel = os.path.relpath(os.path.join(r, f), live)
                if rel in seen or rel in staged or not f.endswith(('.rs', '.toml', '.json')):
                    continue
                seen.add(rel)
                if sha(os.path.join(overlay, rel)) != sha(os.path.join(live, rel)):
                    b.append(rel)
    line = f'{time.strftime("%H:%M:%S")} {label}: overlay {overlay}; stage files compared {len(staged)}, different {len(a)}; packages {len(packages)}, other sources compared {len(seen)}, different {len(b)}'
    print(line, flush=True)
    with open(out, 'a', encoding='utf8') as handle:
        handle.write(line + '\n' + ''.join(f'  stage differs: {x}\n' for x in a) + ''.join(f'  source differs: {x}\n' for x in b))
def wait(marker):
    while True:
        text = open(log, encoding='utf8', errors='replace').read() if os.path.exists(log) else ''
        if marker in text: return True
        if 'ended with exit code' in text: return False
        time.sleep(3)
if wait('Compiling semio-framework-replica-engine '): check('while the engine compiles')
if wait('Compiling semio-framework-replica-daemon'): check('while the daemon compiles')
if wait('Finished `test` profile'): check('at the end of the compile')

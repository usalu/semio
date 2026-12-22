"""🧪️ Proves on a throwaway tree that the read-only check never writes and the lander refuses any dry mode: mtimes and hashes of tree, sources, manifest and rollback folders stay unchanged under check-ours.py and under every dry-named call of land-ours.py; an AST scan finds no write path in the read-only modules; land-ours.py still lands, and refuses drift."""
import ast, hashlib, json, os, subprocess, sys, tempfile
H = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ROLLBACK = tempfile.mkdtemp(); os.environ['LAND_ROLLBACK_ROOT'] = ROLLBACK
fail = 0
def check(name, got, want):
    global fail
    print(('ok   ' if got == want else 'FAIL ') + name + ('' if got == want else f' (expected {want!r}, got {got!r})')); fail |= got != want
def snapshot(*roots):
    out = {}
    for r in roots:
        for base, _, files in os.walk(r):
            for n in files:
                p = os.path.join(base, n); st = os.stat(p); out[p] = (st.st_mtime_ns, hashlib.sha256(open(p, 'rb').read()).hexdigest())
    return out
def run(tool, *args):
    return subprocess.run([sys.executable, os.path.join(H, tool), *args], capture_output=True, text=True).returncode
work = tempfile.mkdtemp(); tree, src = os.path.join(work, 'tree'), os.path.join(work, 'src'); os.makedirs(os.path.join(tree, 'a')); os.makedirs(src)
open(os.path.join(tree, 'a/lib.ts'), 'w').write('export function one(){return 1}\n')
open(os.path.join(src, 'lib.ts'), 'w').write('export function one(){return 1}\nexport function two(){return 2}\n')
open(os.path.join(src, 'main.ts'), 'w').write('import {two} from "./lib.ts";\nconsole.log(two());\n')
digest = lambda p: hashlib.sha256(open(p, 'rb').read()).hexdigest()
man = [{'path': 'a/lib.ts', 'base': digest(os.path.join(tree, 'a/lib.ts')), 'new': digest(os.path.join(src, 'lib.ts')), 'source': os.path.join(src, 'lib.ts')},
       {'path': 'a/main.ts', 'base': None, 'new': digest(os.path.join(src, 'main.ts')), 'source': os.path.join(src, 'main.ts')}]
mpath = os.path.join(work, 'manifest.json'); json.dump(man, open(mpath, 'w'))
os.makedirs(ROLLBACK, exist_ok=True); before = snapshot(work, ROLLBACK); folders = set(os.listdir(ROLLBACK))
check('check-ours.py says the manifest may land', run('check-ours.py', mpath, tree), 0)
for dry in ('--dry', '--dry-run', 'dry', 'DRYRUN'):
    check('land-ours.py refuses ' + dry + ' with 64', run('land-ours.py', mpath, tree, dry), 64)
check('no file of tree, sources, manifest or rollback changed', snapshot(work, ROLLBACK) == before, True)
check('no rollback folder was created', set(os.listdir(ROLLBACK)) == folders, True)
WRITES = {('os', 'remove'), ('os', 'replace'), ('os', 'rename'), ('os', 'makedirs'), ('os', 'mkdir'), ('os', 'unlink'), ('os', 'rmdir'), ('os', 'chmod'), ('shutil', 'copy'), ('shutil', 'copy2'), ('shutil', 'copyfile'), ('shutil', 'move'), ('shutil', 'rmtree'), ('subprocess', 'run'), ('subprocess', 'Popen'), ('json', 'dump')}
def write_paths(path):
    hits = []
    for node in ast.walk(ast.parse(open(path).read())):
        if isinstance(node, ast.Call):
            f = node.func
            if isinstance(f, ast.Attribute) and isinstance(f.value, ast.Name) and (f.value.id, f.attr) in WRITES: hits.append(f.value.id + '.' + f.attr)
            if isinstance(f, ast.Name) and f.id == 'open' and len(node.args) > 1 and isinstance(node.args[1], ast.Constant) and any(c in str(node.args[1].value) for c in 'wax+'): hits.append('open(' + node.args[1].value + ')')
    return hits
for mod in ('check-ours.py', 'land_checks.py', 'import_gate.py'):
    check('no write path in ' + mod, write_paths(os.path.join(H, mod)), [])
check('land-ours.py lands the manifest', run('land-ours.py', mpath, tree), 0)
check('the landed tree holds the new bytes', digest(os.path.join(tree, 'a/main.ts')) == man[1]['new'], True)
check('check-ours.py now reports drift for the same manifest', run('check-ours.py', mpath, tree), 2)
check('land-ours.py refuses the drifted manifest', run('land-ours.py', mpath, tree), 2)
sys.exit(fail)

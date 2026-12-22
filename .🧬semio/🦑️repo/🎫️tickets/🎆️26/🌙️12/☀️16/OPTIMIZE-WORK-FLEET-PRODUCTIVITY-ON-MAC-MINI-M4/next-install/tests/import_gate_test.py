"""🧪️ Tests import_gate against a throwaway tree, with bun's bundler as the oracle: the gate must report a gap exactly when bun cannot bundle the landed result."""
import os, subprocess, sys, tempfile
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
import import_gate as g
BUN = '/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun'
fail = 0
def check(name, got, want):
    global fail
    print(('ok   ' if got == want else 'FAIL ') + name + ('' if got == want else f' (expected {want!r}, got {got!r})')); fail |= got != want
def tree(files):
    root = tempfile.mkdtemp()
    for p, t in files.items(): os.makedirs(os.path.dirname(os.path.join(root, p)), exist_ok=True); open(os.path.join(root, p), 'w').write(t)
    return root
def bun_ok(root, overlay, entry):
    work = tempfile.mkdtemp(); subprocess.run(['cp', '-R', root + '/.', work], check=True)
    for p, b in overlay.items(): os.makedirs(os.path.dirname(os.path.join(work, p)), exist_ok=True); open(os.path.join(work, p), 'wb').write(b)
    return subprocess.run([BUN, 'build', '--target=bun', '--outdir=' + work + '/out', os.path.join(work, entry)], capture_output=True).returncode == 0
live = {'a/lib.ts': 'export function one(){return 1}\n', 'a/types.mjs': 'export const v=1;\n', 'a/types.d.mts': 'export declare const v:number;\nexport type T={v:number};\n'}
root = tree(live)
cases = [
    ('importer without its new module is a gap', {'a/main.ts': b'import {two} from "./new.ts";\nconsole.log(two());\n'}, [('a/main.ts', 'a/new.ts', None)]),
    ('importer with its new module is closed', {'a/main.ts': b'import {two} from "./new.ts";\nconsole.log(two());\n', 'a/new.ts': b'export function two(){return 2}\n'}, []),
    ('a named import the exporter lacks is a gap', {'a/main.ts': b'import {one,three} from "./lib.ts";\nconsole.log(one(),three());\n'}, [('a/main.ts', 'a/lib.ts', 'three')]),
    ('the exporter landing in the same set closes it', {'a/main.ts': b'import {one,three} from "./lib.ts";\nconsole.log(one(),three());\n', 'a/lib.ts': b'export function one(){return 1}\nexport function three(){return 3}\n'}, []),
    ('types declared by a .d.mts count for the .mjs', {'a/main.ts': b'import {v,type T} from "./types.mjs";\nconst x:T={v};console.log(x);\n'}, []),
]
for name, overlay, want in cases:
    got = g.gaps(root, overlay); check(name, got, want)
    check(name + ' (bun agrees)', bun_ok(root, overlay, 'a/main.ts'), want == [])
worker = {'a/new.ts': b'export function two(){return 2}\n', 'a/lib.ts': b'export function one(){return 1}\nexport function three(){return 3}\n'}
ov = {'a/main.ts': b'import {two} from "./new.ts";\nimport {three} from "./lib.ts";\nconsole.log(two(),three());\n'}
added, left = g.close_over(root, ov, worker.get)
check('close_over pulls the new module and the superset exporter from the worker', (sorted(added), left), (['a/lib.ts', 'a/new.ts'], []))
check('close_over result bundles (bun)', bun_ok(root, ov, 'a/main.ts'), True)
ov2 = {'a/main.ts': b'import {three} from "./lib.ts";\nconsole.log(three());\n'}
added, left = g.close_over(root, ov2, {'a/lib.ts': b'export function three(){return 3}\n'}.get)
check('a worker exporter that drops tree lines is not pulled; the gap stays', (added, left), ([], [('a/main.ts', 'a/lib.ts', 'three')]))
broken = tree({**live, 'a/old.ts': 'import {gone} from "./lib.ts";\nconsole.log(gone);\n'})
check('a gap the tree already has is not charged to a landing that keeps it', g.new_gaps(broken, {'a/old.ts': b'import {gone} from "./lib.ts";\nconsole.log(gone, 1);\n'}), [])
check('a gap the landing adds is charged', g.new_gaps(broken, {'a/old.ts': b'import {gone,also} from "./lib.ts";\nconsole.log(gone,also);\n'}), [('a/old.ts', 'a/lib.ts', 'also')])
sys.exit(fail)

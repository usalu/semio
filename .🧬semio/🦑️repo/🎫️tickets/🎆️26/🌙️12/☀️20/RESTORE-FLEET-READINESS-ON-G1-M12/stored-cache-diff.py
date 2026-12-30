"""🧾 Produce exact-base configuration and fixture review diffs in memory."""
import difflib
import hashlib
from pathlib import Path

here = Path(__file__).parent
root = Path('🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed')
items = [
    (root/'🚦️trampoline/🧬️recovery.json', '9bc89e07b51e6c253e854fa853b2b202b23296dceddb5a0c0955e359be34800c', [('"commands": [["tools", "setup"], ["tools", "verify"], ["doctor"]]', '"commands": [["tools", "setup"], ["tools", "verify"], ["doctor"], ["cache", "status"]]')]),
    (root/'🧪️tests/🚦️trampoline/🟦️.ts', '1212b77d87db0ef2c87f1244eb84f75b0397f7a65ee101183bae05d264b06e9f', [('  expect((await run(root,["cache","status"],{...env,SEMIO_CACHE_BACKGROUND:undefined})).code).toBe(0);', '  await promote(root);expect((await run(root,["cache","status"],{...env,SEMIO_CACHE_BACKGROUND:undefined})).code).toBe(0);'), ('const current=await fresh();expect((await run(current,["cache","status"],', 'const current=await fresh();await promote(current);expect((await run(current,["cache","status"],')]),
]
diff = ''
for path, expected, replacements in items:
    raw = path.read_bytes()
    if hashlib.sha256(raw).hexdigest() != expected: raise ValueError(f'changed base: {path}')
    original = raw.decode(); changed = original
    for old,new in replacements:
        if changed.count(old) != 1: raise ValueError('ambiguous anchor')
        changed = changed.replace(old,new,1)
    diff += ''.join(difflib.unified_diff(original.splitlines(keepends=True), changed.splitlines(keepends=True), fromfile='a/'+str(path), tofile='b/'+str(path)))
out = here/'🗑️generated/stored-cache-candidate.patch'
try:
    with out.open('x') as stream: stream.write(diff)
except FileExistsError:
    if out.read_text() != diff: raise ValueError('existing diff differs')
print(out)

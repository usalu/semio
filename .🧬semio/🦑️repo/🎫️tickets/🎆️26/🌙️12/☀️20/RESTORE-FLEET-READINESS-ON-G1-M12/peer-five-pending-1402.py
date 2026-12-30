"""🧱 Reproduce a pending stage appearing during a gate child."""
from hashlib import sha256
from pathlib import Path
import sys

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
source = (generated / "peer-five-cache-fixed.mjs").read_bytes()
assert sha256(source).hexdigest() == "aaab1ac98525d1d359b26f48570f95cced718e8b31a5fdf2cc33361539159fb4"
mode = sys.argv[1]
assert mode in ("baseline", "guarded")
candidate = source.decode()
if mode == "guarded":
    seam = " const currentExpected=nativeExpectedRecordV1(entry,present);"
    assert candidate.count(seam) == 1
    candidate = candidate.replace(seam, " if(!nativeStageClearV1(entry))return false;\n"+seam, 1)
base = (generated / "peer-five-cache-fixed.ts").read_bytes()
assert sha256(base).hexdigest() == "94eb1a60afd1e81be9ac9daed8ae538a79feefaad74354884a9cb0d56593016e"
test = base.decode().split('const entry=join(root,"entry")',1)[0].replace('peer-five-cache-fixed.mjs',f'peer-five-pending-{mode}.mjs')
test = test.replace('peer-five-cache.cases.json','peer-five-pending.cases.json').replace('peer-five-cache.schema.json','peer-five-pending.schema.json').replace('join(base,"peer-five-cache-")','join(base,"peer-five-pending-")')
needle = r'printf x >> "$TRACE"\n'
assert test.count(needle) == 1
test = test.replace(needle,r'printf x >> "$TRACE"\nprintf %s custody > "$PENDING"\n')
test += (ticket / "peer-five-pending-tail.ts.txt").read_text().replace("MODE", f'"{mode}"')
for path, value in ((generated/f"peer-five-pending-{mode}.mjs",candidate),(generated/f"peer-five-pending-{mode}.ts",test)):
    if path.exists():
        assert path.read_text() == value
    else:
        path.write_text(value)
    print(path.name,sha256(value.encode()).hexdigest())

from pathlib import Path
from hashlib import sha256
import os, subprocess

root = Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/🏅️standards/🔖️1/🪆️subsets/✳️any")
assets = root / '🖼️assets'
pack = assets / '🔩️high-strength-connection/🎒️.pack.semio'
dsl = assets / '🔩️high-strength-connection/🔩️high-strength-connection/🗣️.dsl.semio'
original = pack.read_bytes()
source = dsl.read_bytes()
assert sha256(original).hexdigest() == 'f50283f38fbbdb533e0089f566cc56acb15d0049446fd9b89bb56f5ec295617f'
assert sha256(source).hexdigest() == '6fa517876e3fef99873239197fe5a49c877a4300929bb958a170366197995d71'
before = {str(p): sha256(p.read_bytes()).hexdigest() for p in assets.rglob('*') if p.is_file() and p != pack}
env = os.environ.copy()
env.update(SEMIO_UPDATE_GOLDEN='1', SEMIO_UPDATE_GOLDEN_EXAMPLE='high-strength-connection', SEMIO_UPDATE_GOLDEN_PACK_HEX=original.hex(), SEMIO_UPDATE_GOLDEN_DSL_HEX=source.hex())
command = ['repo', 'capacity', 'run', '--memory=3000', '--cpu=1', '--', 'repo', 'cargo', '--store=shared', '--configuration=prototype', '--parallelism=1', '--offload=never', '--', 'test', '--manifest-path', str(root / '📚️examples/📦️packages/🦀️rust/Cargo.toml'), '--lib', 'pack_twins::every_pack_and_json_twin_equals_the_dsl_document_of_its_example']
result = subprocess.run(command, env=env)
after = {str(p): sha256(p.read_bytes()).hexdigest() for p in assets.rglob('*') if p.is_file() and p != pack}
assert before == after, 'another asset changed during the producer'
print('pack SHA-256:', sha256(pack.read_bytes()).hexdigest(), flush=True)
raise SystemExit(result.returncode)

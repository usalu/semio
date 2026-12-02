import hashlib
from pathlib import Path

root = Path(__file__).parent
source = root / '🗑️generated/bim-profiled-core.wasm'
target = root / '🗑️generated/bim-profiled-core-angular-fixed.wasm'
expected = 'ec2353293fef91b9cd19ce4935b44d2c04353ce2f30bf65eab0cc2bef23be33e'
data = bytearray(source.read_bytes())
if hashlib.sha256(data).hexdigest() != expected:
    raise SystemExit('unexpected original core digest')
site = 0x9e5da1d
if data[site:site + 5] != bytes.fromhex('20052015a2'):
    raise SystemExit('unexpected axis length and sweep sequence')
data[site:site + 2] = b'\x01\x01'
data[site + 4] = 0x01
target.write_bytes(data)
print('output', target)
print('sha256', hashlib.sha256(data).hexdigest())
print('patched offsets', hex(site), hex(site + 1), hex(site + 4))

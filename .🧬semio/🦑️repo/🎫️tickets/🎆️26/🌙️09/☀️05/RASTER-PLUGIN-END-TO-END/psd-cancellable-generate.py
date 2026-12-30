import json, struct
from pathlib import Path
D = Path(__file__).parent
F = json.loads((D / 'psd-cancellable-extent.json').read_text())
u16 = lambda n: struct.pack('>H', n)
u32 = lambda n: struct.pack('>I', n)
w,h = F['width'],F['height']
rowbytes = F['rowBytes']
channel = 2 + 2*h + rowbytes*h
name = F['expectedLayer'].encode('ascii')
pascal = bytes([len(name)]) + name
pascal += b'\0' * (-len(pascal) % 4)
extra = u32(0) + u32(0) + pascal
record = struct.pack('>iiiiH',0,0,h,w,4)
for ident in (0,1,2,-1): record += struct.pack('>hI',ident,channel)
record += b'8BIMnorm' + bytes([255,0,0,0]) + u32(len(extra)) + extra
info_size = 2 + len(record) + 4*channel
padded = info_size + (-info_size % 4)
layer_size = 4 + padded + 4
out = D / '🗑️generated' / 'psd-cancellable-large.psd'
out.parent.mkdir(exist_ok=True)
with out.open('wb', buffering=8192) as f:
    f.write(b'8BPS' + u16(1) + bytes(6) + u16(4) + u32(h) + u32(w) + u16(8) + u16(3))
    f.write(u32(0) + u32(0) + u32(layer_size) + u32(padded) + struct.pack('>h',-1) + record)
    for value in F['pixel']:
        f.write(u16(1))
        for _ in range(h): f.write(u16(rowbytes))
        row = bytes([129,value]) * (w//128)
        for _ in range(h): f.write(row)
    f.write(bytes(padded - info_size) + u32(0) + u16(1))
    for _ in range(4*h): f.write(u16(rowbytes))
    for value in F['pixel']:
        row = bytes([129,value]) * (w//128)
        for _ in range(h): f.write(row)
assert out.stat().st_size == F['declaredBytes'] < F['ingressMaximumBytes']
print(out, out.stat().st_size)

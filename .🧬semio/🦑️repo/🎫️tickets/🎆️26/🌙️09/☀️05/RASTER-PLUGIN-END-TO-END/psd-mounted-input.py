import json, struct, sys
from pathlib import Path
D = Path(__file__).parent
F = json.loads((D / 'psd-mounted-acceptance.json').read_text())
edited = '--edited' in sys.argv[2:]
u16 = lambda n: struct.pack('>H', n)
u32 = lambda n: struct.pack('>I', n)
sized = lambda data: u32(len(data)) + data
rect = lambda t,l,b,r: struct.pack('>iiii', t,l,b,r)
def block(key, data):
    return b'8BIM' + key + u32(len(data)) + data + b'\0' * (len(data) % 2)
def make(name, rgba=None, mask=None, divider=None, hidden=False, opacity=255):
    area = rect(0,0,1,2) if rgba else rect(0,0,0,0)
    planes = [] if rgba is None else [(i, bytes(rgba[(3 if i == -1 else i)::4])) for i in [0,1,2,-1]]
    if mask is not None: planes.append((-2,bytes(mask)))
    channels = b''.join(struct.pack('>hI', ident, len(data)+2) for ident,data in planes)
    m = b'' if mask is None else rect(0,0,1,2) + bytes([0,0,0,0])
    raw_name = name.encode('ascii')
    pascal = bytes([len(raw_name)]) + raw_name
    pascal += b'\0' * (-len(pascal) % 4)
    extra = sized(m) + u32(0) + pascal
    if divider is not None:
        extra += block(b'lsct',u32(divider) + (b'8BIMnorm' if divider != 3 else b''))
    record = area + u16(len(planes)) + channels + b'8BIMnorm' + bytes([opacity,0,2 if hidden else 0,0]) + sized(extra)
    payload = b''.join(u16(0)+data for _,data in planes)
    return record,payload
records = [make(F['base']['name'],F['base']['rgba']), make('</Layer group>',divider=3), make(F['layer']['name'],F['layer']['rgba'],F['layer']['mask'],hidden=edited,opacity=F['layer']['opacity']), make(F['group'],divider=1)]
info = struct.pack('>h', -len(records)) + b''.join(r for r,p in records) + b''.join(p for r,p in records)
info += b'\0' * (-len(info) % 4)
layer_section = sized(info) + u32(0)
composite = bytes(F['editedRgba'] if edited else F['initialRgba'])
planes = b''.join(composite[i::4] for i in range(4))
header = b'8BPS' + u16(1) + bytes(6) + u16(4) + u32(1) + u32(2) + u16(8) + u16(3)
out = (Path(sys.argv[1]) if len(sys.argv) > 1 else D / '🗑️generated') / 'psd-mounted-acceptance.psd'
out.parent.mkdir(parents=True, exist_ok=True)
out.write_bytes(header + u32(0) + u32(0) + sized(layer_section) + u16(0) + planes)
bad = out.with_name("psd-mounted-refusal.psd")
bad.write_bytes(header + u32(0) + u32(8) + b"8BIM")
print(out, bad)

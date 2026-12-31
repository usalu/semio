import json, struct, sys, zlib
from pathlib import Path
D = Path(__file__).parent
F = json.loads((D / 'psd-mounted-acceptance.json').read_text())
source = Path(sys.argv[1]) if len(sys.argv) > 1 else D / '🗑️generated' / 'psd-mounted-acceptance.psd'
edited = '--edited' in sys.argv[2:]
data = source.read_bytes()

def require(condition, message):
    if not condition:
        raise SystemExit(message)

require(data[:6] == b'8BPS\0\1' and struct.unpack_from('>IIHH', data, 14) == (1, 2, 8, 3), 'Expected RGB8 PSD with the acceptance canvas extent')
pos = 26
def u16():
    global pos
    n = struct.unpack_from('>H', data, pos)[0]; pos += 2; return n
def u32():
    global pos
    n = struct.unpack_from('>I', data, pos)[0]; pos += 4; return n
def section():
    global pos
    n = u32(); start = pos; pos += n
    require(pos <= len(data), 'PSD section extends beyond the file')
    return start, pos
section(); section(); layer_start, layer_end = section()
pos = layer_start
info_start, info_end = section()
require(info_end <= layer_end, 'PSD layer records extend beyond the layer-and-mask section')
pos = info_start
count = struct.unpack_from('>h', data, pos)[0]; pos += 2
records = []
for _ in range(abs(count)):
    bounds = struct.unpack_from('>iiii',data,pos); pos += 16
    channels = []
    for _ in range(u16()):
        ident = struct.unpack_from('>h',data,pos)[0]; pos += 2; channels.append((ident,u32()))
    require(data[pos:pos+4] == b'8BIM', 'Missing PSD layer blend signature')
    blend = data[pos+4:pos+8]; pos += 8
    opacity, clipping, flags, _ = data[pos:pos+4]; pos += 4
    extra_start, extra_end = section(); pos = extra_start
    require(extra_end <= info_end, 'PSD layer metadata extends beyond the layer records')
    mask_start, mask_end = section(); mask = None
    require(mask_end <= extra_end, 'PSD user mask extends beyond the layer metadata')
    if mask_end-mask_start >= 18: mask = (struct.unpack_from('>iiii',data,mask_start),data[mask_start+16],data[mask_start+17])
    section(); n = data[pos]; pos += 1; name = data[pos:pos+n].decode('latin1'); pos += n; pos += (-(n+1)) % 4
    divider = None
    while pos + 12 <= extra_end and data[pos:pos+4] == b'8BIM':
        key = data[pos+4:pos+8]; pos += 8
        size = u32(); value = data[pos:pos+size]; pos += size + (size & 1)
        if key == b'luni': name = value[4:4+4*0+struct.unpack_from('>I',value)[0]*2].decode('utf-16be')
        if key in (b'lsct',b'lsdk'): divider = struct.unpack_from('>I',value)[0]
    pos = extra_end
    records.append(dict(name=name, bounds=bounds, channels=channels, opacity=opacity, flags=flags, blend=blend, mask=mask, divider=divider))
def unpackbits(row):
    out = bytearray(); at = 0
    while at < len(row):
        n = struct.unpack_from('b', row, at)[0]; at += 1
        if 0 <= n <= 127: out.extend(row[at:at+n+1]); at += n+1
        elif -127 <= n < 0: out.extend(row[at:at+1] * (1-n)); at += 1
    return bytes(out)
for record in records:
    planes = {}
    for ident, length in record['channels']:
        require(pos + length <= info_end, 'PSD pixel plane extends beyond the layer records')
        body = data[pos:pos+length]; pos += length
        method = struct.unpack_from('>H',body)[0]
        if method == 0: pixels = body[2:]
        elif method == 1:
            bounds = record['mask'][0] if ident == -2 else record['bounds']; rows = max(0,bounds[2]-bounds[0])
            lengths = struct.unpack_from('>' + 'H'*rows, body, 2); at = 2 + 2*rows; pixels = b''
            for size in lengths: pixels += unpackbits(body[at:at+size]); at += size
        elif method == 2: pixels = zlib.decompress(body[2:])
        else: raise ValueError(f'unsupported channel compression {method}')
        planes[ident] = pixels
    record['planes'] = planes
require(0 <= info_end - pos <= 3 and not any(data[pos:info_end]), 'Unexpected trailing PSD layer data')
require([r['divider'] for r in records] == [None, 3, None, 1], 'PSD group structure or layer order changed')
base, _, layer, group = records
require((base['name'], layer['name'], group['name']) == (F['base']['name'], F['layer']['name'], F['group']), 'PSD layer or group names changed')
require(base['bounds'] == layer['bounds'] == (0, 0, 1, 2), 'PSD pixel layer extent changed')
require(group['blend'] == b'norm', 'PSD group must retain normal blending')
require(layer['mask'] is not None and layer['mask'][0] == layer['bounds'] and layer['mask'][2] & 2 == 0, 'PSD masked layer must retain an enabled user mask at its original extent')
require(layer['opacity'] == F['layer']['opacity'], 'PSD masked-layer opacity changed')
require(bool(layer['flags'] & 2) == edited, 'PSD masked-layer visibility does not match the requested edit')
for rec, spec in [(base,F['base']),(layer,F['layer'])]:
    for ident in [0,1,2,-1]:
        at = 3 if ident == -1 else ident
        require(rec['planes'].get(ident) == bytes(spec['rgba'][at::4]), f'PSD pixel plane {ident} changed for {rec["name"]}')
require(layer['planes'].get(-2) == bytes(F['layer']['mask']), 'PSD user mask samples changed')
pos = layer_end
require(struct.unpack_from('>H', data, 12)[0] == 4, 'Expected four merged PSD planes')
method = u16()
if method == 0: merged = data[pos:pos+8]
elif method == 1:
    lengths = [u16() for _ in range(4)]
    merged = b''
    for size in lengths: merged += unpackbits(data[pos:pos+size]); pos += size
elif method == 2: merged = zlib.decompress(data[pos:])
else: raise ValueError(f'unsupported composite compression {method}')
expected = F['editedRgba'] if edited else F['initialRgba']
require(merged == b''.join(bytes(expected[i::4]) for i in range(4)), 'PSD merged pixels differ from the expected rendering')
print('PSD records, editable group, mask, planes and visibility validated:', source)

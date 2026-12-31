import struct
import zlib
from pathlib import Path

fixtures = Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures')
for original, output, wide, mode in [('rgb8-raw-layers.psd','rgb8-rle-layers-synthetic.psd',False,'rle'),('rgb8-raw-layers-synthetic.psb','rgb8-rle-layers-synthetic.psb',True,'rle'),('rgb8-raw-layers.psd','rgb8-mixed-layers-synthetic.psd',False,'mixed'),('rgb8-raw-layers-synthetic.psb','rgb8-mixed-layers-synthetic.psb',True,'mixed'),('rgb8-raw-layers.psd','rgb8-zip-layers-synthetic.psd',False,'zip'),('rgb8-raw-layers-synthetic.psb','rgb8-zip-layers-synthetic.psb',True,'zip'),('rgb8-raw-layers.psd','rgb8-predicted-layers-synthetic.psd',False,'prediction'),('rgb8-raw-layers-synthetic.psb','rgb8-predicted-layers-synthetic.psb',True,'prediction')]:
    source = (fixtures / original).read_bytes()
    at = 26
    for _ in range(2):
        length, = struct.unpack_from('>I', source, at)
        at += 4 + length
    section_start = at
    size_fmt = '>Q' if wide else '>I'
    size_bytes = 8 if wide else 4
    section_size, = struct.unpack_from(size_fmt, source, at)
    at += size_bytes
    info_size, = struct.unpack_from(size_fmt, source, at)
    at += size_bytes
    info_end = at + info_size
    count, = struct.unpack_from('>h', source, at)
    at += 2
    records = []
    for _ in range(abs(count)):
        start = at
        top,left,bottom,right = struct.unpack_from('>iiii',source,at)
        at += 16
        n, = struct.unpack_from('>H',source,at)
        at += 2
        entries = []
        for _ in range(n):
            ident, = struct.unpack_from('>h',source,at)
            size, = struct.unpack_from(size_fmt,source,at+2)
            entries.append((ident,size,at+2-start))
            at += 2+size_bytes
        at += 12
        extra_size, = struct.unpack_from('>I',source,at)
        at += 4
        extra = source[at:at+extra_size]
        mask_size, = struct.unpack_from('>I',extra,0)
        mask_rect = struct.unpack_from('>iiii',extra,4) if mask_size else None
        at += extra_size
        records.append([bytearray(source[start:at]),entries,(top,left,bottom,right),mask_rect])
    encoded = []
    for record,entries,rect,mask_rect in records:
        for ident,size,length_at in entries:
            channel = source[at:at+size]
            at += size
            assert channel[:2] == b'\0\0'
            top,left,bottom,right = mask_rect if ident == -2 else rect
            width,height = right-left,bottom-top
            assert len(channel)-2 == width*height
            rows = []
            for row in range(height):
                raw = channel[2+row*width:2+(row+1)*width]
                packed = b''.join(bytes([len(part)-1])+part for part in (raw[i:i+128] for i in range(0,len(raw),128)))
                rows.append(packed)
            table = b''.join(struct.pack('>I' if wide else '>H',len(row)) for row in rows)
            if mode in ('zip','prediction'):
                plain = bytearray(channel[2:])
                if mode == 'prediction':
                    for row in range(height):
                        start = row * width
                        for i in range(width-1,0,-1): plain[start+i] = (plain[start+i]-plain[start+i-1]) & 255
                data = struct.pack('>H',2 if mode == 'zip' else 3) + zlib.compress(plain)
            else:
                data = channel if mode == 'mixed' and ident in (-1,1) else b'\0\1' + table + b''.join(rows)
            struct.pack_into(size_fmt,record,length_at,len(data))
            encoded.append(data)
    assert at == info_end
    info = struct.pack('>h',count) + b''.join(record for record,_,_,_ in records) + b''.join(encoded)
    if len(info)%2: info += b'\0'
    trailing = source[info_end:section_start+size_bytes+section_size]
    section = struct.pack(size_fmt,len(info)) + info + trailing
    result = source[:section_start] + struct.pack(size_fmt,len(section)) + section + source[section_start+size_bytes+section_size:]
    (fixtures/output).write_bytes(result)
    print(output,len(result),len(records),len(encoded))

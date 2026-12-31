import struct
from pathlib import Path
f=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures')
s=(f/'rgb8-raw-layers-synthetic.psb').read_bytes(); expected=[row.split('|') for row in (f/'editable-raw-layers.txt').read_text().splitlines()]
assert s[:6]==b'8BPS\x00\x02';p=26
for _ in range(2):n=int.from_bytes(s[p:p+4],'big');p+=4+n
n=int.from_bytes(s[p:p+8],'big');p+=8;layer_end=p+n
n=int.from_bytes(s[p:p+8],'big');p+=8;info_end=p+n
count=abs(struct.unpack_from('>h',s,p)[0]);p+=2;records=[]
for _ in range(count):
    rect=struct.unpack_from('>iiii',s,p);p+=16;n=int.from_bytes(s[p:p+2],'big');p+=2;channels=[]
    for _ in range(n):c,l=struct.unpack_from('>hQ',s,p);p+=10;channels.append((c,l))
    assert s[p:p+4]==b'8BIM';blend=s[p+4:p+8];opacity,clipping,flags=s[p+8:p+11];p+=12;n=int.from_bytes(s[p:p+4],'big');p+=4;extra=s[p:p+n];p+=n
    records.append((rect,channels,blend,opacity,clipping,flags,extra))
for i,(rect,channels,blend,opacity,clipping,flags,extra) in enumerate(records):
    planes={}
    for c,n in channels:
        data=s[p:p+n];p+=n;assert len(data)==n and data[:2]==b'\0\0';planes[c]=data[2:]
    top,left,bottom,right=rect;size=(bottom-top)*(right-left)
    rgba=bytes(v for x in range(size) for v in (planes[0][x],planes[1][x],planes[2][x],planes[-1][x] if -1 in planes else 255))
    fields=expected[i];assert fields[1]==','.join(map(str,rect)) and fields[2:5]==list(map(str,(opacity,clipping,flags))) and fields[5]==blend.hex() and fields[6]==rgba.hex() and fields[8]==planes.get(-2,b'').hex() and fields[9]==extra.hex()
assert p<=info_end<=layer_end
print(f'{count} wide PSB layer records, signed rectangles, planes, masks and extra spans matched the neutral PSD witness')

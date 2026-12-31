import struct
from pathlib import Path
f = Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures')
s = (f / 'rgb8-raw-layers.psd').read_bytes(); p = 26
for _ in range(2):
    n = int.from_bytes(s[p:p+4],'big'); p += 4+n
prefix = s[6:p]; outer = int.from_bytes(s[p:p+4],'big'); p += 4; layer_end = p+outer
info = int.from_bytes(s[p:p+4],'big'); p += 4; info_end = p+info
signed_count = struct.unpack_from('>h',s,p)[0]; p += 2
records=[]; sizes=[]
for _ in range(abs(signed_count)):
    fixed=s[p:p+16]; p+=16; n=int.from_bytes(s[p:p+2],'big'); p+=2; rows=[]
    for _ in range(n):
        channel,length=struct.unpack_from('>hI',s,p);p+=6;rows.append((channel,length));sizes.append(length)
    blend=s[p:p+12];p+=12; extra_len=int.from_bytes(s[p:p+4],'big'); extra=s[p:p+4+extra_len];p+=4+extra_len
    records.append(fixed+struct.pack('>H',n)+b''.join(struct.pack('>hQ',channel,length) for channel,length in rows)+blend+extra)
channels=s[p:p+sum(sizes)];p+=sum(sizes); assert p<=info_end
wide_info=struct.pack('>h',signed_count)+b''.join(records)+channels+s[p:info_end]
wide_layer=struct.pack('>Q',len(wide_info))+wide_info+s[info_end:layer_end]
psb=b'8BPS'+struct.pack('>H',2)+prefix+struct.pack('>Q',len(wide_layer))+wide_layer+s[layer_end:]
(f/'rgb8-raw-layers-synthetic.psb').write_bytes(psb)
print(f'Converted {len(records)} fixture records to PSB wide channel and section lengths; retained {len(channels)} channel bytes')

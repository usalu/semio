import struct
from pathlib import Path

fixtures=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures')
source=(fixtures/'mounted-editable-synthetic.psd').read_bytes()
expected=(fixtures/'mounted-editable-layers.txt').read_text().splitlines()
at=26
for _ in range(2): length,=struct.unpack_from('>I',source,at);at+=4+length
section,=struct.unpack_from('>I',source,at);at+=4;info,=struct.unpack_from('>I',source,at);at+=4;end=at+info;count,=struct.unpack_from('>h',source,at);at+=2;records=[]
for index in range(abs(count)):
    rect=struct.unpack_from('>iiii',source,at);at+=16;n,=struct.unpack_from('>H',source,at);at+=2;channels=[]
    for _ in range(n): ident,length=struct.unpack_from('>hI',source,at);at+=6;channels.append((ident,length))
    assert source[at:at+8]==b'8BIMnorm';at+=12;size,=struct.unpack_from('>I',source,at);at+=4;extra=source[at:at+size];at+=size
    mask_size,=struct.unpack_from('>I',extra,0);mask=extra[4:4+mask_size];pos=4+mask_size;blending,=struct.unpack_from('>I',extra,pos);assert blending==0;pos+=4;name_len=extra[pos];name=extra[pos+1:pos+1+name_len].decode('ascii');pos+=1+name_len;pos+=(-pos)%4
    section_kind=0
    while pos<len(extra):
        assert extra[pos:pos+4]==b'8BIM';key=extra[pos+4:pos+8];length,=struct.unpack_from('>I',extra,pos+8);body=extra[pos+12:pos+12+length];pos+=12+length+length%2
        assert key==b'lsct';section_kind,=struct.unpack_from('>I',body,0)
    records.append((index,rect,mask,name,section_kind,channels))
rows=[];depth=0
for index,rect,mask,name,section_kind,channels in records:
    if section_kind==3: kind='group-end';depth+=1
    elif section_kind in (1,2): kind='group-start';depth-=1;assert depth>=0
    else: kind='pixel'
    planes={}
    for ident,length in channels:
        chunk=source[at:at+length];at+=length;assert chunk[:2]==b'\0\0';planes[ident]=chunk[2:]
    if kind=='pixel':
        n=(rect[2]-rect[0])*(rect[3]-rect[1]);rgba=bytes(v for i in range(n) for v in (planes[0][i],planes[1][i],planes[2][i],planes.get(-1,bytes([255])*n)[i]));mask_pixels=planes.get(-2,b'')
        if mask: assert len(mask)==20 and struct.unpack_from('>iiii',mask,0)==rect and mask[16:18]==b'\0\0'
    else: assert not channels and not mask;rgba=mask_pixels=b''
    rows.append(f'{index}|{name}|{kind}|{rgba.hex()}|{mask_pixels.hex()}')
assert depth==0 and at<=end and end-at<=3 and not any(source[at:end]);assert rows==expected
print(f'{len(rows)} named pixel/group events and mask samples matched')

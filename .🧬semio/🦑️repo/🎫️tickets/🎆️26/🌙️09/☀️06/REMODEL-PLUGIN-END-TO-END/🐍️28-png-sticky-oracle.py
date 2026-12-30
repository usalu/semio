import json, struct, zlib
from pathlib import Path
root=Path('/Users/ueli/Documents/semio')
fixture=root/'✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧰️kit/📦️mesh-files/🧪️tests/🧫️fixtures/🧩️corrupt.png.json'
case=json.loads(fixture.read_text())
def decode(data):
 if data[:8]!=b'\x89PNG\r\n\x1a\n': raise ValueError('signature')
 pos=8; fragments=[]; dimensions=None
 while pos<len(data):
  length=struct.unpack('>I',data[pos:pos+4])[0];kind=data[pos+4:pos+8];payload=data[pos+8:pos+8+length];crc=struct.unpack('>I',data[pos+8+length:pos+12+length])[0]
  if zlib.crc32(kind+payload)&0xffffffff!=crc:raise ValueError('CRC')
  if kind==b'IHDR':
   width,height,depth,colour,compression,filtering,interlace=struct.unpack('>IIBBBBB',payload)
   if (depth,colour,compression,filtering,interlace)!=(8,6,0,0,0):raise ValueError('unexpected format')
   dimensions=(width,height)
  if kind==b'IDAT':fragments.append(payload)
  pos+=length+12
  if kind==b'IEND':break
 width,height=dimensions;stride=width*4;raw=zlib.decompress(b''.join(fragments));assert len(raw)==height*(stride+1)
 rows=[]
 for y in range(height):
  line=raw[y*(stride+1):(y+1)*(stride+1)];assert line[0]==0;rows.append(line[1:])
 return width,height,rows
valid=bytes(case['pngBytes']);width,height,rows=decode(valid);assert (width,height)==(8,4)
for i in range(2):
 actual=[(sum(rows[2*i+dy][4*(2*x+dx)+c] for dy in range(2) for dx in range(2))+2)//4 for c in range(4) for x in [0]]
 assert actual==case['expectedRgba'][i]
bad=bytearray(valid);bad[case['corruptOffset']]^=1
try:decode(bad)
except ValueError as e:assert str(e)=='CRC'
else:raise AssertionError('bad CRC accepted')
print('independent zlib PNG decode, scaled RGBA and corrupt CRC passed')

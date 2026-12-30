import json,pathlib,struct,zlib
p=pathlib.Path(__file__).parent
cases=json.loads((p/'png-band-zlib-fixtures.json').read_text())
for i,c in enumerate(cases):
 data=(p/'🗑️generated'/f'png-band-{i}.png').read_bytes();assert data[:8]==b'\x89PNG\r\n\x1a\n';pos=8;packed=b'';seen=[]
 while pos<len(data):
  size=struct.unpack_from('>I',data,pos)[0];kind=data[pos+4:pos+8];body=data[pos+8:pos+8+size];crc=struct.unpack_from('>I',data,pos+8+size)[0];assert zlib.crc32(kind+body)==crc;pos+=12+size;seen.append(kind)
  if kind==b'IHDR':assert struct.unpack('>IIBBBBB',body)==(c['width'],c['height'],8,6,0,0,0)
  if kind==b'IDAT':packed+=body
 assert seen[0]==b'IHDR' and seen[-1]==b'IEND' and seen.count(b'IDAT')>1
 raw=zlib.decompress(packed);stride=c['width']*4;expected=bytes(c['rgba']);assert len(raw)==(stride+1)*c['height']
 for y in range(c['height']):assert raw[y*(stride+1)]==0 and raw[y*(stride+1)+1:(y+1)*(stride+1)]==expected[y*stride:(y+1)*stride]
print('Python zlib, PNG CRC and independent pixels: %d cases passed'%len(cases))

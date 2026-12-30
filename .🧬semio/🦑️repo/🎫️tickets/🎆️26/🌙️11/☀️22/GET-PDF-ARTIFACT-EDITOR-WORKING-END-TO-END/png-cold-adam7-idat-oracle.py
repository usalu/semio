from pathlib import Path
import io,json,struct,zlib
from PIL import Image

ticket=Path(__file__).parent;gen=ticket/"🗑️generated"
def rows(data):
 assert data[:8]==b"\x89PNG\r\n\x1a\n";at=8;result=[]
 while at<len(data):
  length=int.from_bytes(data[at:at+4],"big");kind=data[at+4:at+8];body=data[at+8:at+8+length];end=at+12+length
  assert end<=len(data) and zlib.crc32(kind+body)==int.from_bytes(data[at+8+length:end],"big")
  result.append((kind,body));at=end
  if kind==b"IEND":break
 return result
def chunk(kind,data):return struct.pack(">I",len(data))+kind+data+struct.pack(">I",zlib.crc32(kind+data))
cases=[]
for name in ("adam7-37x33.png","adam7-1x1.png","adam7-indexed.png"):
 source=(gen/name).read_bytes();original=rows(source);raw=zlib.decompress(b"".join(body for kind,body in original if kind==b"IDAT"));expected=Image.open(io.BytesIO(source)).convert("RGBA").tobytes()
 for level in (0,1,9):
  packed=zlib.compress(raw,level)
  for split in (1,2,3,11,1024):
   output=bytearray(b"\x89PNG\r\n\x1a\n");inserted=False
   for kind,body in original:
    if kind==b"IDAT":
     if not inserted:
      output+=chunk(kind,b"")
      for at in range(0,len(packed),split):output+=chunk(kind,packed[at:at+split])
      output+=chunk(kind,b"");inserted=True
    else:output+=chunk(kind,body)
   result=rows(output);pieces=[body for kind,body in result if kind==b"IDAT"]
   assert b"".join(pieces)==packed and zlib.decompress(b"".join(pieces))==raw
   assert Image.open(io.BytesIO(output)).convert("RGBA").tobytes()==expected
   assert len(result)<=(len(output)-8)//12
   cases.append({"fixture":name,"level":level,"split":split,"pngBytes":len(output),"idatBytes":len(packed),"idatChunks":len(pieces),"allChunks":len(result),"maxChunksFromInputBytes":(len(output)-8)//12})
print(json.dumps({"validCases":len(cases),"largestInput":max(x["pngBytes"] for x in cases),"largestChunkCount":max(x["allChunks"] for x in cases),"representative":cases[:5],"sourceFacts":"borrowed IDAT slices; metadata vector still allocated","oracle":["Pillow","Python zlib CRC and decompression"]},indent=2))

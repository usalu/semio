import base64,json,struct,zlib
from pathlib import Path
p=Path(__file__).parent/"🧪️native-model-file-set.json"
f=json.loads(p.read_text())
doc=f["document"]; files={x["name"]:base64.b64decode(x["base64"],validate=True) for x in f["files"]}
assert doc["buffers"][0]["uri"] in files and doc["images"][0]["uri"] in files
assert len(files[doc["buffers"][0]["uri"]])==doc["buffers"][0]["byteLength"]==36
assert struct.unpack("<9f",files["mesh.bin"])==(0,0,0,1,0,0,0,1,0)
png=files["albedo.png"];assert png[:8]==b"\x89PNG\r\n\x1a\n"
pos=8; chunks=[]
while pos<len(png):
 n=struct.unpack_from(">I",png,pos)[0];kind=png[pos+4:pos+8];body=png[pos+8:pos+8+n];crc=struct.unpack_from(">I",png,pos+8+n)[0]
 assert zlib.crc32(kind+body)==crc;chunks.append((kind,body));pos+=n+12
assert pos==len(png) and chunks[-1][0]==b"IEND"
assert zlib.decompress(b"".join(v for k,v in chunks if k==b"IDAT"))==b"\x00\xff\x00\x00\xff"
print("neutral glTF references, BIN positions and PNG chunks validated")

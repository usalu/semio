from pathlib import Path
import json, struct, zlib
cases=json.loads(Path("🧰️framework/🔨️modules/🔲️pixels/📷️png/✍️encode/🎟️work/🧪️tests/🔣️.json").read_text())["cases"]
for case in cases:
 w,h=case["width"],case["height"]
 pixels=bytes(case["rgba"]) if "rgba" in case else bytes(i*case["patternMultiplier"]%256 for i in range(w*h*4))
 filtered=b"".join(b"\0"+pixels[y*w*4:(y+1)*w*4] for y in range(h))
 stream=bytearray(b"\x78\x01")
 for start in range(0,len(filtered),4096):
  block=filtered[start:start+4096];n=len(block);stream.extend(bytes([int(start+n==len(filtered))])+struct.pack("<HH",n,n^65535)+block)
 stream.extend(struct.pack(">I",zlib.adler32(filtered)))
 def chunk(tag,data):return struct.pack(">I",len(data))+tag+data+struct.pack(">I",zlib.crc32(tag+data))
 image=b"\x89PNG\r\n\x1a\n"+chunk(b"IHDR",struct.pack(">IIBBBBB",w,h,8,6,0,0,0))+chunk(b"IDAT",stream)+chunk(b"IEND",b"")
 assert len(image)==case["encodedBytes"] and zlib.decompress(stream)==filtered
 at=8
 while at<len(image):
  n=struct.unpack_from(">I",image,at)[0];tag=image[at+4:at+8];body=image[at+8:at+8+n];assert struct.unpack_from(">I",image,at+8+n)[0]==zlib.crc32(tag+body);at+=12+n
 assert at==len(image)
 print(w,h,len(image),"independent zlib decompression and PNG CRC passed")

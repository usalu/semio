#!/usr/bin/env python3
"""🎞️ Writes the language-agnostic APNG refusal fixture of the shared PNG decoder from the standard library only: usage `apng-refusal-fixture.py <decoder-fixture.json> <raster-import-fixture.json>`."""
import base64,json,struct,sys,zlib

def chunk(kind,data):
    body=kind+data
    return struct.pack(">I",len(data))+body+struct.pack(">I",zlib.crc32(body)&0xffffffff)

def frame(rgba,width,height):
    row=b"\x00"+bytes(rgba)*width
    return zlib.compress(row*height)

def png(width,height,idat,extra_before_idat=(),extra_after_idat=()):
    ihdr=struct.pack(">IIBBBBB",width,height,8,6,0,0,0)
    return b"\x89PNG\r\n\x1a\n"+chunk(b"IHDR",ihdr)+b"".join(extra_before_idat)+chunk(b"IDAT",idat)+b"".join(extra_after_idat)+chunk(b"IEND",b"")

def fctl(sequence,width,height):
    return chunk(b"fcTL",struct.pack(">IIIIIHHBB",sequence,width,height,0,0,1,10,0,0))

W=H=2
RED=[255,0,0,255]
BLUE=[0,0,255,255]
first=frame(RED,W,H)
second=frame(BLUE,W,H)
actl=chunk(b"acTL",struct.pack(">II",2,0))
animated=png(W,H,first,[actl,fctl(0,W,H)],[fctl(1,W,H),chunk(b"fdAT",struct.pack(">I",2)+second)])
static=png(W,H,first)
broken=bytearray(png(W,H,first,[actl,fctl(0,W,H)],[fctl(1,W,H),chunk(b"fdAT",struct.pack(">I",2)+second)]))
at=broken.index(b"acTL")+4+8
broken[at]^=0xff
limits={"maxPixels":16777216,"maxBytes":67108864,"maxChunks":65536}
red=RED*(W*H)
rows=[
    {"name":"two-frame APNG","input":{"data":list(animated),**limits},"frames":2,"defaultImage":{"width":W,"height":H,"pixels":red},"requireStatic":{"outcome":"animated"}},
    {"name":"static PNG of the default frame","input":{"data":list(static),**limits},"frames":1,"defaultImage":{"width":W,"height":H,"pixels":red},"requireStatic":{"outcome":"decoded"}},
    {"name":"acTL with a corrupt checksum","input":{"data":list(bytes(broken)),**limits},"frames":None,"defaultImage":None,"requireStatic":{"outcome":"invalid","message":"PNG CRC mismatch"}},
]
def dump(rows):
    lines=[]
    for row in rows:
        encoded=json.dumps(row,separators=(", ",": "))
        lines.append("  "+encoded)
    return "[\n"+",\n".join(lines)+"\n]\n"
open(sys.argv[1],"w",encoding="utf8").write(dump(rows))

def data_url(data):
    return "data:image/png;base64,"+base64.b64encode(data).decode("ascii")
raster={
    "faultCode":"raster.import.animated-png",
    "notices":{"en":"Animated PNG files are not supported. Choose a still PNG.","de":"Animierte PNG-Dateien werden nicht unterstützt. Eine Einzelbild-PNG-Datei wählen."},
    "cases":[
        {"name":"two-frame APNG is refused","payload":data_url(animated),"outcome":"refused"},
        {"name":"static PNG still imports","payload":data_url(static),"outcome":"imported","width":W,"height":H,"pixels":red},
    ],
}
with open(sys.argv[2],"w",encoding="utf8") as handle:
    handle.write("{\n  \"faultCode\": "+json.dumps(raster["faultCode"])+",\n  \"notices\": "+json.dumps(raster["notices"],ensure_ascii=False)+",\n  \"cases\": [\n"+",\n".join("    "+json.dumps(row,separators=(", ",": ")) for row in raster["cases"])+"\n  ]\n}\n")

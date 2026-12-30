#!/usr/bin/env python3
"""Detached bounded IDAT framing control; not production code."""
import binascii, struct, zlib
from pathlib import Path

SIGNATURE = b"\x89PNG\r\n\x1a\n"
def chunk(kind, payload):
    return struct.pack(">I", len(payload)) + kind + payload + struct.pack(">I", binascii.crc32(kind + payload) & 0xffffffff)

class Sink:
    def __init__(self, width, height, limit):
        self.limit, self.parts, self.size, self.state = limit, [], 0, "open"
        self._write(SIGNATURE + chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)))
    def _write(self, data):
        if self.size + len(data) > self.limit:
            raise ValueError("capacity")
        self.parts.append(data)
        self.size += len(data)
    def feed(self, data):
        if self.state != "open": raise ValueError("terminal")
        if not data: raise ValueError("empty")
        self._write(chunk(b"IDAT", data))
    def finish(self):
        if self.state != "open": raise ValueError("terminal")
        self._write(chunk(b"IEND", b""))
        self.state = "done"
        return b"".join(self.parts)
    def cancel(self):
        if self.state != "open": raise ValueError("terminal")
        self.parts.clear()
        self.size = 0
        self.state = "cancelled"

def refuse(fn, expected):
    try: fn()
    except ValueError as exc:
        assert str(exc) == expected
        return
    raise AssertionError("did not refuse " + expected)

def decode(png):
    assert png[:8] == SIGNATURE
    at, ids, dimensions, ended = 8, [], None, False
    inflater = zlib.decompressobj()
    raw = bytearray()
    while at < len(png):
        assert at + 12 <= len(png)
        n = struct.unpack_from(">I", png, at)[0]
        kind, payload = png[at+4:at+8], png[at+8:at+8+n]
        assert len(payload) == n and at+12+n <= len(png)
        crc = struct.unpack_from(">I", png, at+8+n)[0]
        assert crc == zlib.crc32(kind + payload) & 0xffffffff
        if kind == b"IHDR":
            assert dimensions is None and at == 8 and n == 13
            width,height,depth,color,compression,filtering,interlace = struct.unpack(">IIBBBBB",payload)
            assert (depth,color,compression,filtering,interlace)==(8,6,0,0,0)
            dimensions=(width,height)
        elif kind == b"IDAT":
            assert dimensions is not None and not ended
            ids.append(n)
            raw.extend(inflater.decompress(payload))
        elif kind == b"IEND":
            assert n == 0 and not ended and ids and at+12 == len(png)
            ended = True
        else: raise AssertionError("unexpected chunk")
        at += n + 12
    raw.extend(inflater.flush())
    assert ended and inflater.eof and not inflater.unused_data and not inflater.unconsumed_tail
    width,height=dimensions; stride=width*4
    assert len(raw) == height*(stride+1)
    pixels=bytearray()
    for i in range(height):
        row=raw[i*(stride+1):(i+1)*(stride+1)]
        assert row[0]==0
        pixels.extend(row[1:])
    return dimensions,ids,bytes(pixels)

def main():
    width,height=7,5
    rows=[bytes((255 if c%4==3 else (r*71+c*29)%256 for c in range(width*4))) for r in range(height)]
    compressor=zlib.compressobj(6)
    compressed=[]
    for row in rows:
        part=compressor.compress(b"\0"+row)
        if part: compressed.append(part)
    compressed.append(compressor.flush())
    data=b"".join(compressed)
    boundaries=[1,2,7,3,11]
    sink=Sink(width,height,10000)
    at=0;i=0
    while at<len(data):
        n=boundaries[i%len(boundaries)]
        sink.feed(data[at:at+n]);at+=n;i+=1
    png=sink.finish()
    dimensions,ids,pixels=decode(png)
    assert dimensions==(width,height) and len(ids)>3 and pixels==b"".join(rows)
    refuse(lambda:sink.feed(b"x"),"terminal");refuse(sink.finish,"terminal");refuse(sink.cancel,"terminal")
    small=Sink(width,height,33)
    before=(small.size,list(small.parts))
    refuse(lambda:small.feed(b"x"),"capacity")
    assert (small.size,small.parts)==before
    refuse(small.finish,"capacity")
    assert (small.size,small.parts)==before
    cancelled=Sink(width,height,10000);cancelled.feed(data[:1]);cancelled.cancel()
    assert cancelled.parts==[] and cancelled.size==0
    refuse(lambda:cancelled.feed(b"x"),"terminal");refuse(cancelled.finish,"terminal")
    damaged=bytearray(png);damaged[45]^=1
    try: decode(bytes(damaged))
    except (AssertionError,zlib.error): pass
    else: raise AssertionError("bad CRC accepted")
    out=Path(__file__).parent/"🗑️generated"/"png-stream-framing-control"
    out.mkdir(parents=True,exist_ok=True)
    (out/"control.png").write_bytes(png)
    try:
        import fitz
    except ImportError:
        print("PyMuPDF unavailable; stdlib verified")
    else:
        pix=fitz.Pixmap(str(out/"control.png"))
        assert (pix.width,pix.height)==(width,height)
        assert pix.n in (3,4)
        actual=pix.samples
        for i in range(width*height):
            assert actual[i*pix.n:i*pix.n+3]==pixels[i*4:i*4+3]
        print("PyMuPDF independently decoded RGB pixels")
    print("stdlib validated %d IDAT chunks, CRC, pixels, capacity and terminal controls"%len(ids))
if __name__=="__main__": main()

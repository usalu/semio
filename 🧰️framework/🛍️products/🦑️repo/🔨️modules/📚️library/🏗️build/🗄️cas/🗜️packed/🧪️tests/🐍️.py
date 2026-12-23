#!/usr/bin/env python3
"""🔮️ Independent oracle of packed objects: `read <packed>` prints the SHA-256, declared and real length of the content; `write <content> <packed>` writes the packed form. It shares no code with the store."""
import hashlib, json, struct, sys, zlib

def read(path):
    data = open(path, "rb").read()
    magic, declared = struct.unpack("<4sQ", data[:12])
    assert magic == b"SCZ1", magic
    stream = zlib.decompressobj(-15)
    content = stream.decompress(data[12:]) + stream.flush()
    assert stream.eof and not stream.unused_data
    print(json.dumps({"sha256": hashlib.sha256(content).hexdigest(), "declared": declared, "length": len(content)}))

def write(source, target):
    content = open(source, "rb").read()
    packer = zlib.compressobj(6, zlib.DEFLATED, -15)
    open(target, "wb").write(struct.pack("<4sQ", b"SCZ1", len(content)) + packer.compress(content) + packer.flush())

{"read": read, "write": write}[sys.argv[1]](*sys.argv[2:])

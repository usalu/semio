"""🔎️ Checks SPR edit operation fields in the saved browser archive."""

import hashlib
import json
import sys


class Cursor:
    def __init__(self, data):
        self.data = data
        self.position = 0

    def take(self, count):
        start = self.position
        self.position += count
        assert self.position <= len(self.data)
        return self.data[start:self.position]

    def byte(self):
        return self.take(1)[0]

    def varint(self):
        value = 0
        for shift in range(0, 64, 7):
            byte = self.byte()
            value |= (byte & 127) << shift
            if byte < 128:
                return value
        raise ValueError("unterminated varint")

    def field(self):
        return self.take(self.varint())

    def tagged_id(self):
        tag = self.byte()
        assert tag in (0, 1, 2, 3)
        if tag == 0:
            self.field()
        else:
            self.varint()
            if tag == 2:
                self.take(16)

    def timestamp(self):
        tag = self.byte()
        assert tag in (0, 1, 2)
        self.field() if tag == 0 else self.varint()


def crc32c(data):
    crc = 0xFFFFFFFF
    for byte in data:
        crc ^= byte
        for _ in range(8):
            crc = (crc >> 1) ^ (0x82F63B78 if crc & 1 else 0)
    return crc ^ 0xFFFFFFFF


def edit_binaries(edit):
    assert edit.byte() == 2
    presence = edit.byte()
    assert not presence & 12
    edit.tagged_id()
    edit.timestamp()
    if presence & 1:
        edit.tagged_id()
    if presence & 2:
        edit.timestamp()
    for flag in (64, 128):
        if presence & flag:
            edit.field()
    line = edit.byte()
    assert line in (0, 1)
    if line:
        edit.field()
    for direction in ("forward", "inverse"):
        if direction == "inverse" and not presence & 32:
            return
        for _ in range(edit.varint()):
            flags = edit.byte()
            assert flags in (1, 2, 3)
            if flags & 1:
                edit.field().decode()
            binary = edit.field() if flags & 2 else b""
            yield direction, len(binary), binary[:8].hex(), hashlib.sha256(binary).hexdigest()


with open(sys.argv[1]) as source:
    for member in json.load(source)["members"]:
        owner = Cursor(bytes(member["envelope_pack"]))
        owner.field()
        spr = Cursor(owner.take(len(owner.data) - owner.position))
        assert spr.take(32)[:8] == b"\x89SPR\r\n\x1a\n"
        while spr.position < len(spr.data):
            start = spr.position
            body = spr.field()
            assert int.from_bytes(spr.take(4), "little") == crc32c(body)
            trailer = int.from_bytes(spr.take(4), "little")
            assert trailer == spr.position - start
            if body[0] == 4:
                assert body[1] == 2
                for operation in edit_binaries(Cursor(body[2:])):
                    print(member["owner"]["slot"], *operation)

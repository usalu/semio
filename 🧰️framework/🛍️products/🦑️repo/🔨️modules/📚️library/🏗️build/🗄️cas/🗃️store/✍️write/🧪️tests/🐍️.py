"""🐍️ Independent writer of the same cases: the buffered writer of CPython over a raw file that accepts only what the case allows. Reads cases from standard input, answers per case the written bytes and their sha256."""
import hashlib
import io
import json
import sys


class Narrow(io.RawIOBase):
    def __init__(self, accepts):
        self.accepts, self.turn, self.held = accepts, 0, bytearray()

    def writable(self):
        return True

    def write(self, data):
        count = min(len(data), self.accepts[self.turn % len(self.accepts)])
        self.turn += 1
        self.held += bytes(data[:count])
        return count


def play(case):
    raw = Narrow(case["accepts"])
    writer = io.BufferedWriter(raw, buffer_size=1)
    writer.write(bytes(case["bytes"]))
    writer.flush()
    return {"bytes": list(raw.held), "sha256": hashlib.sha256(raw.held).hexdigest()}


print(json.dumps([play(case) for case in json.load(sys.stdin)]))

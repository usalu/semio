"""🧪 Language-neutral model of quoted borrowed-field progress."""
import unittest
from dataclasses import dataclass

@dataclass(frozen=True)
class Quote:
    copy: int
    capacity: int = 0
    work: int = 1

class Field:
    def __init__(self, source):
        self.source = source
        self.offset = 0
        self.phase = "init"
        self.length = 0
        self.shift = 0
        self.byte = None
        self.output = bytearray()
        self.scanned = 0
        self.closed = False

    def quote(self):
        if self.phase == "init": return Quote(64)
        if self.phase == "length": return Quote(16 if self.byte is None else 24)
        if self.phase == "reserve": return Quote(24, self.length)
        if self.phase == "copy": return Quote(33, work=2)
        if self.phase == "validate": return Quote(19)
        if self.phase == "transfer": return Quote(88)
        return Quote(0, work=0)

    def turn(self, grant, fuel):
        q = self.quote()
        if self.closed or grant.copy < q.copy or grant.capacity < q.capacity or fuel < q.work:
            return False
        if self.phase == "init": self.phase = "length"
        elif self.phase == "length":
            if self.byte is None:
                self.byte = self.source[self.offset]; self.offset += 1
            else:
                b = self.byte; self.byte = None
                self.length |= (b & 127) << self.shift
                if b < 128: self.phase = "reserve"
                else: self.shift += 7
        elif self.phase == "reserve": self.phase = "copy" if self.length else "transfer"
        elif self.phase == "copy":
            self.output.append(self.source[self.offset]); self.offset += 1
            if len(self.output) == self.length: self.phase = "validate"
        elif self.phase == "validate":
            self.scanned += 1
            if self.scanned == self.length:
                self.output.decode("utf-8"); self.phase = "transfer"
        elif self.phase == "transfer": self.phase = "done"
        return True

    def close(self):
        self.closed = True
        self.output.clear()

class GrantModel(unittest.TestCase):
    def test_exact_quote_and_insufficient_axes(self):
        value = ("é" * 70).encode()
        receiver = Field(bytes([0x8c, 1]) + value)
        allocations = []
        while receiver.phase != "done":
            q = receiver.quote()
            before = (receiver.phase, receiver.offset, bytes(receiver.output), receiver.scanned)
            if q.copy:
                self.assertFalse(receiver.turn(Quote(q.copy - 1, q.capacity), q.work))
                self.assertEqual((receiver.phase, receiver.offset, bytes(receiver.output), receiver.scanned), before)
            if q.capacity:
                self.assertFalse(receiver.turn(Quote(q.copy, q.capacity - 1), q.work))
                allocations.append(q.capacity)
            if q.work:
                self.assertFalse(receiver.turn(q, q.work - 1))
            self.assertTrue(receiver.turn(q, q.work))
        self.assertEqual(bytes(receiver.output), value)
        self.assertEqual(allocations, [len(value)])

    def test_cancellation_at_each_prefix(self):
        value = b"\x05hello"
        baseline = Field(value)
        steps = 0
        while baseline.phase != "done":
            q = baseline.quote(); baseline.turn(q, q.work); steps += 1
        for stop in range(steps + 1):
            receiver = Field(value)
            for _ in range(stop):
                q = receiver.quote(); receiver.turn(q, q.work)
            receiver.close()
            self.assertFalse(receiver.turn(Quote(1000, 1000), 1000))
            self.assertEqual(receiver.output, bytearray())

if __name__ == "__main__": unittest.main()

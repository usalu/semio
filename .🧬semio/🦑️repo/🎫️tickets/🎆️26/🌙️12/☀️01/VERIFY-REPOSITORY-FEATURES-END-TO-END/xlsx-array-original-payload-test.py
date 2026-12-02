"""🧪 Independent neutral decoder for the array command wire fixture."""
import json
from pathlib import Path
import unittest

fixture = json.loads(Path(__file__).with_name("xlsx-array-original-payload.json").read_text())

def decode(data):
    if data[:3] != bytes([0, 1, 2]):
        raise ValueError("header")
    offset = 3
    fields = []
    for _ in range(3):
        length = shift = 0
        while True:
            if offset == len(data) or shift >= 70:
                raise ValueError("length")
            b = data[offset]
            offset += 1
            if shift == 63 and b > 1:
                raise ValueError("overflow")
            length |= (b & 127) << shift
            if b < 128:
                break
            shift += 7
        if length > len(data) - offset:
            raise ValueError("truncated")
        fields.append(data[offset:offset + length].decode("utf-8"))
        offset += length
    if offset != len(data):
        raise ValueError("trailing")
    return fields

class ArrayWire(unittest.TestCase):
    def test_valid(self):
        for case in fixture["valid"]:
            self.assertEqual(decode(bytes.fromhex(case["wire"])), case["fields"])
    def test_invalid(self):
        for wire in fixture["invalid"]:
            with self.subTest(wire=wire), self.assertRaises((ValueError, UnicodeDecodeError)):
                decode(bytes.fromhex(wire))

if __name__ == "__main__":
    unittest.main()

"""🧮️ Independent derivation of the snapshot retirement copy constants.

A pending untouched `Option<String>` is cold: its retirement drops the string in place (release only, copy 0), so the only
physical copy besides the payload is the one header move of the `Option<T>` into the retirement frame, then one header move for publication.
"""
import ctypes
import json
import pathlib
import unittest

FIXTURES = pathlib.Path(__file__).parent / "🧫️fixtures"


def option_string_header(word: int) -> int:
    class Header(ctypes.Structure):
        _fields_ = [("capacity", ctypes.c_size_t), ("pointer", ctypes.c_void_p), ("length", ctypes.c_size_t)]

    return ctypes.sizeof(Header) * word // ctypes.sizeof(ctypes.c_size_t)


class RetirementCopy(unittest.TestCase):
    def test_encode_owner_constants(self):
        producer = json.loads((FIXTURES / "🎟️encode-owner" / "🔣️.json").read_text())["producer"]
        copied, cursor = producer["retirementCopy"], producer["cursorRetirementCopy"]
        for law, handoff in ((copied, 0), (cursor, cursor["cursorHandoffHeaderCount"])):
            for row in law["headers"]:
                header = option_string_header(row["nativeWordBytes"])
                self.assertEqual(row["headerBytes"], header)
                self.assertEqual(row["intermediateRetirementBytes"], header)
                self.assertEqual(
                    row["aggregateBytes"],
                    law["payloadBytes"] + row["intermediateRetirementBytes"] + (handoff + law["publicationHeaderCount"]) * header,
                )

    def test_cursor_transfer_constants(self):
        transfers = json.loads((FIXTURES / "🛬️cursor.json").read_text())["headerTransfers"]
        for word, bytes_ in transfers["intermediateRetirementBytes"].items():
            self.assertEqual(bytes_, option_string_header(int(word)))


if __name__ == "__main__":
    unittest.main()

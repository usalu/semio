from io import BytesIO
from pathlib import Path
import gzip
import runpy
import unittest

CHECK = runpy.run_path(str(Path(__file__).with_name("release-smoke.py")))


class WasmCoreSmoke(unittest.TestCase):
    def test_core_payload_and_complete_gzip(self):
        valid = gzip.compress(b"\x00asm\x01\x00\x00\x00", mtime=0)
        check = CHECK["verify_wasm_core"]
        check(BytesIO(valid), "valid.core.wasm.gz.bin")
        for invalid in (
            b"plain data", gzip.compress(b"not Wasm", mtime=0), valid[:-3],
            valid[:-8] + bytes([valid[-8] ^ 1]) + valid[-7:],
        ):
            with self.subTest(payload=invalid.hex()), self.assertRaisesRegex(AssertionError, "corrupt.core.wasm.gz.bin"):
                check(BytesIO(invalid), "corrupt.core.wasm.gz.bin")


if __name__ == "__main__":
    unittest.main()

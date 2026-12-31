"""🧪 Exercise Draw release WebAssembly size accounting."""
from importlib.util import module_from_spec, spec_from_file_location
import json
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

TICKET = Path(__file__).parent
SPEC = spec_from_file_location("inventory", TICKET / "verify-pages-inventory-dec28.py")
inventory = module_from_spec(SPEC)
SPEC.loader.exec_module(inventory)
FIXTURE = json.loads((TICKET / "draw-wasm-section-fixture-dec30.json").read_bytes())


class SectionSizes(unittest.TestCase):
    def test_section_sizes_match_the_fixture(self):
        with TemporaryDirectory(dir=TICKET / "🗑️generated") as temporary:
            core = Path(temporary) / "core.wasm"
            core.write_bytes(bytes.fromhex(FIXTURE["coreHex"]))
            self.assertEqual(inventory.wasm_section_sizes(core), {k: v for k, v in FIXTURE.items() if k != "coreHex"})

    def test_truncated_section_and_overflowing_length_are_refused(self):
        with TemporaryDirectory(dir=TICKET / "🗑️generated") as temporary:
            core = Path(temporary) / "core.wasm"
            for bad in (bytes.fromhex(FIXTURE["coreHex"])[:-1], bytes.fromhex("0061736d010000000affffffff1f")):
                core.write_bytes(bad)
                with self.assertRaisesRegex(ValueError, "WebAssembly section"):
                    inventory.wasm_section_sizes(core)


if __name__ == "__main__":
    unittest.main()

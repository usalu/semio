"""🧪 Check that release qualification accepts only exact carrier receipts."""

from hashlib import sha256
from pathlib import Path
import runpy
from tempfile import TemporaryDirectory
import unittest

TICKET = Path(__file__).parent
CARRIER_PAYLOADS = runpy.run_path(str(TICKET / "🐍️qualify-current-block-candidate.py"))["carrier_payloads"]


class CarrierReceiptTests(unittest.TestCase):
    def setUp(self):
        generated = TICKET / "🗑️generated"
        generated.mkdir(exist_ok=True)
        temporary = TemporaryDirectory(prefix="carrier-", dir=generated)
        self.addCleanup(temporary.cleanup)
        self.directory = Path(temporary.name).resolve()
        self.output = self.directory / "run.log"
        self.carriers = {
            "Window": self.directory / "pinned-Window.sbrep",
            "Cylinder": self.directory / "Cylinder-current.sbrep",
            "Sphere": self.directory / "Sphere-current.sbrep",
        }
        self.paths = []
        self.receipts = []
        for role, path in self.carriers.items():
            payload = role.encode()
            path.write_bytes(payload)
            self.paths.append(str(path))
            self.receipts.append(f"{role} {len(payload)} {sha256(payload).hexdigest()}")

    def verify(self):
        self.output.write_text("\n".join([*self.paths, *self.receipts]))
        return CARRIER_PAYLOADS(self.output, self.directory)

    def test_exact_pinned_and_current_carriers_are_accepted(self):
        self.assertEqual(self.verify(), {role: role.encode() for role in self.carriers})

    def test_replaced_current_carrier_is_refused_even_at_the_same_length(self):
        self.carriers["Cylinder"].write_bytes(b"modified")
        with self.assertRaises(ValueError):
            self.verify()

    def test_absent_current_receipt_is_refused(self):
        self.receipts.pop()
        with self.assertRaises(ValueError):
            self.verify()

    def test_ambiguous_receipt_is_refused(self):
        self.receipts.append(self.receipts[0])
        with self.assertRaises(ValueError):
            self.verify()


if __name__ == "__main__":
    unittest.main()

#!/usr/bin/env python3
"""📄 Verify the authored document imports and their replay inputs."""
import json
from pathlib import Path
import unittest

ROOT = Path(__file__).resolve().parent


class DocumentPickerRegression(unittest.TestCase):
    def test_strict_valid_and_refusal_cases(self):
        steps = json.loads((ROOT / "process-actions-machines-import.json").read_text())
        for fmt in ("txt", "json"):
            subset = [s for s in steps if s["name"].startswith(f"I-{fmt} ")]
            valid = next(s for s in subset if "valid" in s["name"] and "files" in s)
            invalid = next(s for s in subset if "garbage" in s["name"] and "files" in s)
            data = (ROOT / valid["files"]["paths"][0]).read_bytes()
            self.assertTrue((ROOT / invalid["files"]["paths"][0]).read_bytes().startswith(b"\x00\x01"))
            if fmt == "txt":
                self.assertTrue(data.startswith(b"semio process.process3d.dsl v1\n"))
                self.assertIn(b'Timber Beam', data)
                expected = "0.174"
            else:
                document = json.loads(data)
                self.assertNotIn("artifactJson", document)
                stock = document["stockPayload"]["solid"]
                tool = document["stepPayloads"][0]["measure"]["tool"]
                self.assertEqual(len(document["stepPayloads"]), 1)
                self.assertEqual(stock["kind"], "box")
                self.assertEqual(tool["kind"], "box")
                volume = stock["width"] * stock["depth"] * stock["height"] - tool["width"] * tool["depth"] * tool["height"]
                self.assertAlmostEqual(volume, 0.9997)
                expected = "0.9997"
            positive = next(s for s in subset if "valid document replaces" in s["name"])
            self.assertIn(expected, positive["js"])
            self.assertIn("Number.isFinite(d.steps.vol)", positive["js"])
            self.assertIn("window.__ref=d", positive["js"])
            refusal = next(s for s in subset if "garbage is refused" in s["name"])
            self.assertIn("cannot be imported", refusal["js"])
            self.assertIn("h.json(d)===h.json(window.__ref)", refusal["js"])


if __name__ == "__main__":
    unittest.main()

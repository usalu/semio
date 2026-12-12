"""🧪️ Verify that a workspace proof accepts only the child challenge and bound frontend."""
import importlib.util
import json
from pathlib import Path
import sqlite3
import sys
import unittest
from unittest.mock import patch

spec = importlib.util.spec_from_file_location("workspace_child_dispatch", Path(__file__).with_name("workspace-child-dispatch.py"))
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)

class ProofTest(unittest.TestCase):
    def test_dispatch_refuses_before_subprocess(self):
        argv = ["proof", "--dispatch", "--source-digest", "a" * 64, "--frontend-run", "20261210T135152612Z-68814-epqrcl"]
        with patch.object(sys, "argv", argv), patch.object(module.subprocess, "Popen", side_effect=AssertionError("unexpected dispatch")):
            with self.assertRaisesRegex(ValueError, "owned descendant cancellation"):
                module.main()

    def test_child_record(self):
        nonce = "a" * 64
        exe = "/verified/repo"
        baseline = {"version":1,"kind":"workspace-materializer-child","nonce":nonce,"toolRepo":exe,"sourceMaterializer":exe}
        db = sqlite3.connect(":memory:")
        try:
            for name, changes, expected in [("valid",{},True),("nonce",{"nonce":"b"*64},False),("tool",{"toolRepo":"/other"},False),("materializer",{"sourceMaterializer":"/other"},False),("extra",{"untrusted":True},False)]:
                value = baseline | changes
                oracle = bool(db.execute("select ? = ? and ? = ? and ? = ? and ? = 5", (value["nonce"],nonce,value["toolRepo"],exe,value["sourceMaterializer"],exe,len(value))).fetchone()[0])
                try:
                    module.child_record(json.dumps(value),nonce,exe)
                    actual = True
                except ValueError:
                    actual = False
                self.assertEqual(expected, oracle, name)
                self.assertEqual(actual, oracle, name)
            with self.assertRaises(ValueError):
                module.child_record(json.dumps(baseline)+"\n"+json.dumps(baseline),nonce,exe)
        finally:
            db.close()

if __name__ == "__main__":
    unittest.main()

"""🧪️ Check a failed Cargo terminal never admits a browser receipt."""
import importlib.util
import sys
sys.dont_write_bytecode=True
import json
from pathlib import Path
import sqlite3
import tempfile
import unittest
from unittest.mock import patch

ROOT=Path(__file__).resolve().parent
spec=importlib.util.spec_from_file_location("cad_private_obj",ROOT/"run-cad-private-obj-after-component.py")
subject=importlib.util.module_from_spec(spec);spec.loader.exec_module(subject)

class TerminalDependency(unittest.TestCase):
 def test_terminal_and_snapshot_gate(self):
  rows=json.loads((ROOT/"cad-terminal-dependency-cases.json").read_text());db=sqlite3.connect(":memory:")
  with tempfile.TemporaryDirectory(dir=ROOT/"🗑️generated") as directory:
   base=Path(directory);log=base/"build.log";receipt=base/"receipt.json"
   for row in rows:
    log.write_text("repo cargo exit %d\n"%row["exit"]);receipt.write_text(json.dumps({"snapshot":row["snapshot"],"sha256":"a"*64}))
    expected=bool(db.execute("select ? = 0 and ? = ?",(row["exit"],row["snapshot"],"sha256:abc123")).fetchone()[0]);self.assertEqual(row["accepted"],expected)
    with patch.object(subject,"RECEIPT",receipt):
     if expected:self.assertEqual(subject.wait_for_component("sha256:abc123",log,1),"a"*64)
     else:
      with self.assertRaises(RuntimeError):subject.wait_for_component("sha256:abc123",log,1)
 def test_no_terminal_is_not_a_failure_receipt(self):
  with tempfile.TemporaryDirectory(dir=ROOT/"🗑️generated") as directory:
   log=Path(directory)/"build.log";log.write_text("grant growth is pending\n")
   with patch.object(subject.time,"monotonic",side_effect=[0,0,2]),patch.object(subject.time,"sleep"):
    with self.assertRaises(TimeoutError):subject.wait_for_component("sha256:abc123",log,1)

if __name__=="__main__":unittest.main()

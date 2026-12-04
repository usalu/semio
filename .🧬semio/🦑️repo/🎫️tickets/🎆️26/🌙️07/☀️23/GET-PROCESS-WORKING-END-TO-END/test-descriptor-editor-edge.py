"""🧪 Ensure a descriptor gate cannot pass without its exact nonzero named test."""
import importlib.util
import json
import sqlite3
from pathlib import Path
import unittest
from tempfile import TemporaryDirectory
from unittest.mock import patch
p=Path(__file__).parent / "run-descriptor-editor-edge.py"
spec=importlib.util.spec_from_file_location("gate", p)
gate=importlib.util.module_from_spec(spec);spec.loader.exec_module(gate)
class GateTest(unittest.TestCase):
 def test_exact_test(self):
  row="running 1 test\ntest descriptor_is_fresh ... ok\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out"
  self.assertTrue(gate.named_result(row))
  for wrong in (row.replace("running 1 test","running 0 tests"),row.replace("descriptor_is_fresh","other"),row.replace("1 passed","0 passed"),row.replace(" ... ok"," ... FAILED")):
   self.assertFalse(gate.named_result(wrong))
 def test_live_fallback_is_refused(self):
  self.assertTrue(gate.live_fallback("The source snapshot could not be taken (snapshot-base-lock-busy); the command runs on the live tree."))
  self.assertFalse(gate.live_fallback("Capturing a consistent source snapshot for repo cargo ..."))
 def test_final_receipt_refuses_live_fallback(self):
  cases=json.loads(p.with_name("descriptor-freshness-receipt-cases.json").read_text())
  with sqlite3.connect(":memory:") as database:
   for row in cases:
    lines=["running 1 test", "test descriptor_is_fresh ... ok", "test result: ok. 1 passed; 0 failed; 0 ignored;"] if row["namedTest"] else []
    lines.extend("Result is bound to source snapshot sha256:"+root for root in row["roots"])
    if row["liveFallback"]: lines.append("The command did not take a snapshot; the command runs on the live tree.")
    independent=database.execute("SELECT ? = 0 AND ? AND ? = 1 AND NOT ?", (row["exit"],row["namedTest"],len(row["roots"]),row["liveFallback"])).fetchone()[0]
    with self.subTest(row["name"]):
     receipt=gate.finish_result("\n".join(lines),row["exit"])
     self.assertEqual(receipt["valid"],row["valid"])
     self.assertEqual(receipt["valid"],bool(independent))
 def test_capture_retry_preserves_each_attempt(self):
  with TemporaryDirectory(dir=p.parent/"🗑️generated") as scratch:
   root=Path(scratch)
   refused="The required source snapshot could not be taken (Consistent fresh source snapshot required); the command did not start."
   failed="test descriptor_is_fresh ... FAILED"
   good="running 1 test\ntest descriptor_is_fresh ... ok\ntest result: ok. 1 passed; 0 failed; 0 ignored;\nResult is bound to source snapshot sha256:0123"
   for repeats,final,code in [(1,good,0),(3,refused,1),(0,failed,101)]:
    folder=root/str(repeats)
    folder.mkdir()
    sequence=iter([(1,refused)]*repeats+[(code,final)])
    def attempt(_command,_env,output):
     result,body=next(sequence)
     (output/"tool.log").write_text(body)
     return result
    with patch.object(gate,"run_freshness_child",side_effect=attempt) as child:
     verdict=gate.run_freshness_attempts([],{},folder)
    self.assertEqual(verdict["exit"],code)
    self.assertEqual(verdict["valid"],code==0)
    self.assertEqual(child.call_count,min(repeats+1,3))
    self.assertEqual(len(tuple(folder.glob("tool.attempt-*.log"))),min(repeats,2))
    self.assertEqual((folder/"tool.log").read_text(),final)
if __name__ == "__main__": unittest.main()

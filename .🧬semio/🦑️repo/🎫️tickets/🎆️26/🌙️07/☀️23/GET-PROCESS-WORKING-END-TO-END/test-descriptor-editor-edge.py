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
 def test_scheduler_progress_between_named_test_and_result(self):
  progress="Waiting in the scheduler writer queue, position 2; no holder record available"
  row="running 1 test\ntest descriptor_is_fresh ... "+progress+"\nok\ntest result: ok. 1 passed; 0 failed; 0 ignored;\nResult is bound to source snapshot sha256:a782b83a18f3 (root)."
  self.assertTrue(gate.finish_result(row,0)['valid'])
  for bad in (row.replace(progress,"arbitrary output"),row.replace('position 2','position 0'),row.replace('\nok\n','\nnoise\nok\n'),row.replace('\nok\n','\nFAILED\n'),row.replace('running 1 test','running 1 test\nrunning 1 test'),row.replace('test result: ok.','test result: ok. 1 passed; 0 failed; 0 ignored;\ntest result: ok.'),row.replace('test descriptor_is_fresh ...', 'test another ... ok\ntest descriptor_is_fresh ...'),row+'\nResult is bound to source snapshot sha256:abcd'):
   self.assertFalse(gate.finish_result(bad,0)['valid'],bad)
 def test_verify_existing_is_read_only_and_checks_terminal_sources(self):
  with TemporaryDirectory(dir=p.parent/'🗑️generated') as folder:
   root=Path(folder); log=root/'tool.log'; status=root/'status.json'
   log.write_text('running 1 test\ntest descriptor_is_fresh ... Waiting in the scheduler writer queue, position 2; no holder record available\nok\ntest result: ok. 1 passed; 0 failed; 0 ignored;\nResult is bound to source snapshot sha256:a782b83a18f3 (root).')
   original={'exit':0,'namedTests':0,'sources':['a782b83a18f3'],'valid':False}; status.write_text(json.dumps(original))
   self.assertTrue(gate.verify_existing(root)['valid']); self.assertEqual(json.loads(status.read_text()),original)
   status.write_text(json.dumps(dict(original,sources=['other']))); self.assertFalse(gate.verify_existing(root)['valid'])
   status.write_text(json.dumps(dict(original,exit=1))); self.assertFalse(gate.verify_existing(root)['valid'])

 def test_shared_parser_retains_names_and_rejects_other_progress(self):
  from native_libtest_output import passed_libtest_names
  line='test module::child::law ... Waiting in the scheduler writer queue, position 2; no holder record available\nok'
  self.assertEqual(passed_libtest_names(line),['module::child::law'])
  self.assertEqual(passed_libtest_names(line+'\n'+line),['module::child::law','module::child::law'])
  for bad in (line.replace('no holder record available','other'),line.replace('position 2','position 0'),line.replace('\nok','\nnoise\nok'),line.replace('\nok','\nFAILED')):
   self.assertEqual(passed_libtest_names(bad),[])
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

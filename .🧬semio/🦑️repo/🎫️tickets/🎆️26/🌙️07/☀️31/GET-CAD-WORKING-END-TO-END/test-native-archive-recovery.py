"""🧪 Verify exact native archive retry evidence without starting Cargo."""
import importlib.util
import json
from pathlib import Path
import sqlite3
import tempfile
from types import SimpleNamespace
import sys
import unittest
from unittest.mock import patch

sys.dont_write_bytecode=True
HERE=Path(__file__).resolve().parent
sys.path.insert(0,str(HERE))
spec=importlib.util.spec_from_file_location("archive",HERE/"watch-native-archive-recovery.py")
archive=importlib.util.module_from_spec(spec);spec.loader.exec_module(archive)

def sample(kind):
 snapshot="Source snapshot sha256:4d7ead24372f: 177024 files (1 copied).\n"
 full="[repo cargo] the compiler image is still full after the cleanup (4.0 GiB free of 100.0 GiB): the running lanes of other commands hold the space; wait for them or raise the rust partition in the budget policy\n"
 warning="[repo cargo] waiting 60s for compiler image headroom: 4.0 GiB free\n"
 success="     Running tests/cad_editor_import_media-abcdef\nrunning 1 test\ntest "+archive.TEST+" ... ok\ntest result: ok. 1 passed; 0 failed; 0 ignored\n"
 if kind in ("passed","passed-interleaved","wrong-interleaved","bad-heartbeat","failure-interleaved","extra-test","extra-run","wrong-order"):
  body=success;code=0
  if kind in ("passed-interleaved","wrong-interleaved","bad-heartbeat","failure-interleaved"):
   heartbeat="[repo] still working after 16789 s; last phase started: source.inventory.imports"
   if kind=="bad-heartbeat":heartbeat="[unknown] untrusted progress"
   suffix="FAILED" if kind=="failure-interleaved" else "ok"
   body=body.replace("test "+archive.TEST+" ... ok", "test "+archive.TEST+" ... "+heartbeat+"\n"+suffix)
   if kind=="wrong-interleaved":body=body.replace(archive.TEST,"load_budget::other_test")
  if kind=="extra-test":body=body.replace("running 1 test\n","running 1 test\ntest other ... FAILED\n")
  if kind=="extra-run":body=body.replace("running 1 test\n","running 1 test\nrunning 1 test\n")
  if kind=="wrong-order":
   result="test result: ok. 1 passed; 0 failed; 0 ignored\n"
   body=body.replace(result, "").replace("running 1 test\n",result+"running 1 test\n")

 else:
  code=1;body=warning if kind=="warning" else full
  if kind=="executed":body+="     Running tests/cad_editor_import_media-abcdef\n"
  if kind=="test-result":body+="test result: FAILED. 0 passed; 1 failed\n"
  if kind=="rust-error":body+="error[E0308]: mismatched types\n"
  if kind=="generic-error":body="error: unrelated compile failure\n"+body
  if kind=="full-enospc":body="error: failed to write output: No space left on device (os error 28)\n"+body
  if kind=="full-wrapped":body="error: failed to write output: No space left on device (os error 28)\nerror: could not compile `fixture`\n"+body
  if kind=="stale":body+="x"*9000
  if kind=="no-snapshot":snapshot=""
  if kind=="two-snapshot":snapshot+=snapshot
  if kind=="zero":code=0
 terminal=f"Exact native CAD cancellation exit {code}\n"
 if kind=="two-terminal":terminal+=terminal
 return snapshot+body+terminal

class ArchiveRecovery(unittest.TestCase):
 def test_exact_custody_and_evidence_against_sqlite(self):
  rows=json.loads((HERE/"archive-native-recovery-vectors.json").read_text())
  with sqlite3.connect(":memory:") as db:
   for row in rows:
    expected,=db.execute("select case when ? in ('passed','passed-interleaved') then 'passed' when ? in ('full','full-enospc','full-wrapped') then 'retry' else 'refuse' end",(row["shape"],row["shape"])).fetchone()
    self.assertEqual(expected,row["expected"]);self.assertEqual(archive.decide(sample(row["shape"])),expected,row["id"])
 def test_receipt_must_match_exact_test_once(self):
  self.assertTrue(archive.passed(sample("passed")))
  self.assertFalse(archive.passed(sample("passed").replace(archive.TEST,"other")))
  self.assertFalse(archive.passed(sample("passed")+"test "+archive.TEST+" ... ok\n"))
  self.assertFalse(archive.passed(sample("passed")+"test other ... FAILED\n"))
 def test_current_log_does_not_authorize_early_retry(self):
  with patch.object(archive,"ORIGINAL",HERE/"🗑️generated/cad-native-archive-cancellation-cargo-exact.log"):
   if archive.ORIGINAL.is_file() and "Exact native CAD cancellation exit " not in archive.ORIGINAL.read_text(errors="replace"):
    self.assertEqual(archive.decide(archive.ORIGINAL.read_text(errors="replace")),"refuse")

 def test_no_retry_for_killed_owner_after_full_warning(self):
  self.assertEqual(archive.decide(sample("full").replace("exit 1","exit 137")),"refuse")
  self.assertEqual(archive.decide(sample("full").replace("Exact native", "Process received SIGTERM\nExact native")),"refuse")
 def test_watcher_runs_exact_once_after_real_required_gates(self):
  with tempfile.TemporaryDirectory(dir=HERE/"🗑️generated") as folder:
   root=Path(folder);original=root/"original.log";original.write_text(sample("full"));claim=root/"once.json";policy=root/"policy.json"
   policy.write_text(json.dumps({"definitions":{"Protocol":{"const":{"criticalHostFreeBytes":8589934592}}}}));calls=[]
   def run(command,env,log):
    calls.append((command,env["RUST_MIN_STACK"],env["SEMIO_LANGUAGE"]))
    log.write(sample("passed").split("Exact native CAD cancellation exit")[0]);log.flush();return 0
   with patch.object(archive,"GENERATED",root),patch.object(archive,"ORIGINAL",original),patch.object(archive,"CLAIM",claim),patch.object(archive,"POLICY",policy),patch.object(archive,"alive",return_value=False),patch.object(archive,"wait_ready",return_value=True) as ready,patch.object(archive.subprocess,"run",return_value=SimpleNamespace(stdout=str(root))),patch.object(archive.runpy,"run_path",return_value={"run_owned":run}):
    with patch("sys.argv",["watch","--label","first"]):self.assertEqual(archive.main(),0)
    with patch("sys.argv",["watch","--label","second"]):self.assertEqual(archive.main(),2)
   self.assertEqual(len(calls),1);self.assertEqual(calls[0],(archive.COMMAND,"67108864","en"));self.assertEqual(ready.call_args.args[3],8589934592)
   self.assertTrue((root/"cad-native-archive-recovery-first-cargo.log").exists());self.assertEqual(json.loads(claim.read_text())["test"],archive.TEST)
 def test_warden_and_host_floor_both_required(self):
  with tempfile.TemporaryDirectory(dir=HERE/"🗑️generated") as folder:
   root=Path(folder);(root/"state.json").write_text(json.dumps({"mode":"enforce","hold":False,"atMs":1000,"pid":42}))
   for proof,free,want in ((False,9000,False),(True,7999,False),(True,8000,True)):
    clock=[0]
    def sleep(_):clock[0]+=1
    with self.subTest(proof=proof,free=free),patch.object(archive,"alive",return_value=False),patch.object(archive,"confirmed_alive",return_value=proof),patch.object(archive.time,"monotonic",side_effect=lambda:clock[0]),patch.object(archive.time,"time",return_value=1),patch.object(archive.time,"sleep",side_effect=sleep),patch.object(archive.shutil,"disk_usage",return_value=SimpleNamespace(free=free)):
     self.assertEqual(archive.wait_ready([17],root,1,8000,lambda _:None),want)

if __name__=="__main__":unittest.main()

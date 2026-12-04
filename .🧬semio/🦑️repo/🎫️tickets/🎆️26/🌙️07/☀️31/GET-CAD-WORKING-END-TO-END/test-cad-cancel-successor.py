"""🧪 Verify cancellation-bound successor refuses ambiguous evidence."""
import importlib.util,json,sqlite3,sys,tempfile,unittest
from unittest.mock import patch
from pathlib import Path
HERE=Path(__file__).resolve().parent;sys.dont_write_bytecode=True;sys.path.insert(0,str(HERE))
spec=importlib.util.spec_from_file_location("successor",HERE/"watch-cad-cancel-successor.py");module=importlib.util.module_from_spec(spec);spec.loader.exec_module(module)
class Successor(unittest.TestCase):
 def test_vectors(self):
  keys=("cancelled","completed","negativeExit","resource","retired","priorityDone","receiptAbsent")
  with sqlite3.connect(":memory:") as db:
   for row in json.loads((HERE/"cad-cancel-successor-vectors.json").read_text()):
    expected,=db.execute("select ? and ? and ? and ? and ? and ? and ?",tuple(row[k] for k in keys)).fetchone()
    self.assertEqual(bool(expected),row["accepted"],row["id"]);self.assertEqual(module.eligible(*(row[k] for k in keys)),row["accepted"],row["id"])
 def test_scheduler_custody(self):
  old=module.JOB; jobs=["a","b"];state={"jobs":{old:{"seq":601,"runner":old,"tickets":{old:{"state":"cancelled","process":{"pid":73574,"start":module.START}}}}},"finished":[]};events=[{"type":"completed","jobId":old,"exit":"cancelled"},{"type":"completed","jobId":"a","exit":"ok"},{"type":"completed","jobId":"b","exit":"failed"}]
  self.assertTrue(module.scheduler_eligible(state,events,jobs));self.assertFalse(module.scheduler_eligible(state,events[:-1],jobs));self.assertFalse(module.scheduler_eligible(state,[{**events[0],"exit":"ok"},*events[1:]],jobs))
  state["jobs"][old]["tickets"][old]["process"]["pid"]=7;self.assertFalse(module.scheduler_eligible(state,events,jobs))
 def test_disarmed_and_exclusive_claim(self):
  with tempfile.TemporaryDirectory(dir=HERE/"🗑️generated") as folder:
   path=Path(folder);claim=path/"claim.json";evidence={"proof":"bound"}
   jobs=[module.STDIO_JOB,"22345678-1234-1234-1234-123456789abc"]
   args=["watch","--activate","--priority-job",jobs[0],"--priority-job",jobs[1],"--wait-pid","3056","--wait-pid","58751","--wait-pid","2"]
   with patch.object(module,"OUT",path),patch.object(module,"CLAIM",claim),patch.object(module,"proof",return_value=evidence) as proof,patch.object(module.follower.continuation,"run_owned",side_effect=RuntimeError("test-stop")) as launch:
    with patch.object(sys,"argv",["watch"]):self.assertEqual(module.main(),0)
    proof.assert_not_called();launch.assert_not_called();self.assertFalse(claim.exists())
    with patch.object(sys,"argv",args),self.assertRaisesRegex(RuntimeError,"test-stop"):module.main()
    self.assertTrue(claim.is_file());self.assertEqual(launch.call_count,1)
    with patch.object(sys,"argv",args),self.assertRaises(FileExistsError):module.main()
    self.assertEqual(launch.call_count,1)
 def test_required_priority_custody(self):
  base=["watch","--activate","--priority-job",module.STDIO_JOB,"--priority-job","22345678-1234-1234-1234-123456789abc","--wait-pid","3056","--wait-pid","58751","--wait-pid","2"]
  for args in (base[:2]+base[4:],base[:8]+base[10:],base+["--wait-pid","96013"]):
   with patch.object(sys,"argv",args),patch.object(module,"proof") as proof,self.assertRaises(SystemExit):module.main()
   proof.assert_not_called()
 def test_compacted_scheduler_and_cancellation_event(self):
  old=module.JOB;priority=["a","b"]
  state={"jobs":{},"finished":[{"jobId":old,"exit":"cancelled","cancelledTickets":[old]},{"jobId":"a","exit":"ok"},{"jobId":"b","exit":"failed"}]}
  self.assertTrue(module.scheduler_eligible(state,[],priority))
  state["finished"][0]["cancelledTickets"]=[];self.assertFalse(module.scheduler_eligible(state,[],priority))
  state={"jobs":{old:{"seq":601,"runner":old,"tickets":{old:{"state":"live","process":{"pid":73574,"start":module.START}}}}},"finished":[]}
  events=[{"type":"cancelled","ticket":old},{"type":"completed","jobId":old,"exit":"failed"},{"type":"completed","jobId":"a","exit":"ok"},{"type":"completed","jobId":"b","exit":"ok"}]
  self.assertTrue(module.scheduler_eligible(state,events,priority));self.assertFalse(module.scheduler_eligible(state,events[1:],priority))
 def test_concrete_proof_rejects_receipt_and_follower_ambiguity(self):
  with tempfile.TemporaryDirectory(dir=HERE/"🗑️generated") as folder:
   root=Path(folder);job=module.JOB;priority=["a","b"]
   state={"jobs":{},"finished":[{"jobId":job,"exit":"cancelled","cancelledTickets":[job]},{"jobId":"a","exit":"ok"},{"jobId":"b","exit":"failed"}]}
   (root/"cad-fresh-after-disk-preflight-driver.log").write_text("Warm CAD owner PID 73315; verified resource predecessor after-warden-137\n")
   witness={"fullSnapshot":module.SNAPSHOT,"snapshot":"sha256:9ea022bb7faf","leaseOwner":73339,"sourceRoot":"/Users/ueli/.l/3f08/s/repo-4","snapshotReceiptSha256":"a"*64,"trackedSources":{str(x):"b"*64 for x in module.producer.owner.tracked_paths()}}
   (root/"cad-fresh-after-disk-preflight-source-witness.json").write_text(json.dumps(witness))
   follower=root/"cad-fresh-after-disk-preflight-follower.log"
   follower.write_text('Follower PID 74180; awaiting exact warm producer {"warm-owner": 73315, "warm-wrapper": 73304}\nSKIPPED: no authentic successful fresh producer: failed\n')
   log=root/"cad-fresh-after-disk-preflight.log"
   log.write_text("Scoped CAD component build "+json.dumps(module.producer.component_command())+"\nSource snapshot sha256:9ea022bb7faf: test\n[admission] unit semio_hub_cad_component waited 2701 s in the broker queue, longer than the bound of 45 min: it is refused\nrepo cargo exit 1\n")
   with patch.object(module,"OUT",root),patch.object(module,"alive",return_value=False),patch.object(module,"scheduler_state",return_value=(state,[])),patch.object(module,"no_duplicate",return_value=True):
    self.assertEqual(module.proof(priority,[5,6])["snapshot"],module.SNAPSHOT)
    receipt=root/"cad-fresh-after-disk-preflight-receipt.json";receipt.write_text("{}")
    with self.assertRaises(ValueError):module.proof(priority,[5,6])
    receipt.unlink();follower.write_text(follower.read_text()+"unexpected\n")
    with self.assertRaises(ValueError):module.proof(priority,[5,6])
 def test_terminal_classification(self):
  self.assertEqual(module.log_facts(["[admission] unit semio_hub_cad_component waited 2701 s in the broker queue, longer than the bound of 45 min: it is refused","repo cargo exit 1"]),(True,True))
  for lines in (["repo cargo exit 0"],["repo cargo exit 1","repo cargo exit 1"],["repo cargo exit 1"]):self.assertNotEqual(module.log_facts(lines),(True,True))
if __name__=="__main__":unittest.main()

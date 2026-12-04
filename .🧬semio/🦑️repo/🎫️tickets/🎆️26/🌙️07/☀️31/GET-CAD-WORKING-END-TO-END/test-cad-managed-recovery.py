"""🧪 Verify exact managed browser recovery gates."""
import importlib.util,json,sqlite3,sys,tempfile,unittest
from pathlib import Path
from unittest.mock import patch
HERE=Path(__file__).resolve().parent;sys.dont_write_bytecode=True;sys.path.insert(0,str(HERE));spec=importlib.util.spec_from_file_location("recovery",HERE/"recover-cad-managed.py");m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)
class Laws(unittest.TestCase):
 def test_vectors(self):
  keys=("prior","retired","stdio","hub","scheduler","exclusive","noCompeting")
  with sqlite3.connect(":memory:") as db:
   for row in json.loads((HERE/"cad-managed-recovery-vectors.json").read_text()):
    expected,=db.execute("select ? and ? and ? and ? and ? and ? and ?",tuple(row[k] for k in keys)).fetchone();self.assertEqual(bool(expected),row["accepted"]);self.assertEqual(m.eligible(*(row[k] for k in keys)),row["accepted"])
 def test_prior(self):
  row={"version":1,"status":"failed","counts":{"passed":0,"failed":1},"files":[{"file":m.SUITE,"mode":"suite","suite":"cad-managed-browser","status":"failed","pass":0,"fail":1}]}
  self.assertTrue(m.prior_result(row));row["files"][0]["pass"]=1;self.assertFalse(m.prior_result(row));row["files"][0]["pass"]=0;row["files"].append(row["files"][0]);self.assertFalse(m.prior_result(row))
 def test_hub_terminal(self):
  start="Starting hub-authenticated: "+json.dumps(m.HUB_COMMAND,ensure_ascii=False);good=["Observer PID 32544; exact queued job "+m.OLD_HUB+" checkpoint 1; waiting priorities []","Observed exact queued ticket terminal through sequence 2 with no start","Exact timeout, no-start journal and retired priorities verified; dispatching only authenticated Hub phase",start,"hub-authenticated exit 1"]
  self.assertTrue(m.hub_terminal(good));self.assertFalse(m.hub_terminal(good[:-1]));self.assertFalse(m.hub_terminal(good[:3]+["hub-authenticated exit 1"]));self.assertFalse(m.hub_terminal(good+["hub-authenticated exit 0"]))
 def test_priority_scheduler(self):
  job="12345678-1234-1234-1234-123456789abc";status={"running":[],"queued":[],"finished":[{"jobId":m.STDIO,"key":m.STDIO_KEY,"exit":"failed"},{"jobId":job,"key":"run os-hub-ts:two-client-e2e#x","exit":"failed"}]}
  self.assertTrue(m.scheduler_terminal(status,job));status["finished"].pop();self.assertFalse(m.scheduler_terminal(status,job));status["finished"].append({"jobId":job,"key":"run os-hub-ts:two-client-e2e#x","exit":"ok"});status["running"].append({"key":"run os-hub-ts:two-client-e2e#y"});self.assertFalse(m.scheduler_terminal(status,job));status["running"]=[{"key":"test-file:cad-managed-browser"}];self.assertFalse(m.scheduler_terminal(status,job))
 def test_unlinked_stdio_priority_uses_only_exact_retired_owner(self):
  exact={"jobId":"4d0ec22b-bc15-4ea0-aebe-a9902a8fc4c1","key":"cargo --store=shared#8e200cce279e@7b41287312f95d08","exit":"failed"}
  start=["Registration recovery owner PID 24913; awaiting [63447, 63407]","Verified failed owner and corrected source; starting registration only"]
  captured={"watcherPid":24913,"repoPid":3056,"cargoPid":73547,"snapshot":m.STDIO_SNAPSHOT,"receiptSha256":m.STDIO_SOURCE_RECEIPT}
  observer=[f"Watching Stdio Cargo 73547 on {m.STDIO_SNAPSHOT}","No source-bound linked artifact was observed before retirement or timeout"]
  fixtures=json.loads((HERE/"cad-managed-stdio-terminal.schema.json").read_text())["const"]
  with sqlite3.connect(":memory:") as db:
   for row in fixtures:
    alter=row["alter"];linked=alter=="linked";artifact=alter=="artifact"
    status={"finished":[] if alter=="terminal" else [{**exact,"key":"foreign"} if alter=="key" else exact]}
    scoped={**captured,"snapshot":"foreign"} if alter=="source" else captured
    owner=["wrong owner",start[1]] if alter=="owner" else start
    observation=observer[:1] if alter=="observer" else observer
    expected,=db.execute("select ?='none'",(alter,)).fetchone()
    self.assertEqual(bool(expected),row["accepted"],row["id"])
    self.assertEqual(m.stdio_lost_terminal(owner,scoped,observation,status,linked,artifact),row["accepted"],row["id"])
 def test_hub_witness_binding(self):
  witness={"jobId":"a","key":"run os-hub-ts:two-client-e2e#x","sequence":1,"receiptSha256":"a"*64}
  with patch.object(m.runpy,"run_path",return_value={"verify_receipt":lambda:witness}):
   self.assertEqual(m.hub_custody("a"),witness)
   with self.assertRaises(ValueError):m.hub_custody("b")
 def test_disarmed_and_exclusive(self):
  with tempfile.TemporaryDirectory(dir=HERE/"🗑️generated") as d:
   claim=Path(d)/"claim";args=["recover","--activate","--hub-job","12345678-1234-1234-1234-123456789abc"]
   with patch.object(m,"CLAIM",claim),patch.object(m,"proof",return_value={"proof":1}) as proof,patch.object(m,"run",return_value=1) as run:
    with patch.object(sys,"argv",["recover"]):self.assertEqual(m.main(),0)
    proof.assert_not_called();run.assert_not_called()
    with patch.object(sys,"argv",args):self.assertEqual(m.main(),1)
    with patch.object(sys,"argv",args),self.assertRaises(FileExistsError):m.main()
    self.assertEqual(run.call_count,1)
 def test_priority_wait_rechecks_the_existing_observer_before_dispatch(self):
  with tempfile.TemporaryDirectory(dir=HERE/"🗑️generated") as d:
   out=Path(d);job="12345678-1234-1234-1234-123456789abc"
   with patch.object(m,"OUT",out),patch.object(m,"RETIRED",(32544,)),patch.object(m,"CLAIM",out/"claim"),patch.object(m,"alive",side_effect=[True,False]) as live,patch.object(m,"hub_custody",return_value={"jobId":job}),patch.object(m,"sleep") as pause,patch.object(m,"proof",return_value={"verified":True}) as proof,patch.object(m,"run",return_value=0) as run,patch.object(sys,"argv",["recover","--activate","--hub-job",job,"--wait-for-priority"]):
    def still_running(_seconds):
     self.assertFalse((out/"claim").exists())
     proof.assert_not_called();run.assert_not_called()
    pause.side_effect=still_running
    self.assertEqual(m.main(),0)
    self.assertEqual([call.args for call in live.call_args_list],[(32544,),(32544,)])
    self.assertEqual(proof.call_count,2);run.assert_called_once()
if __name__=="__main__":unittest.main()

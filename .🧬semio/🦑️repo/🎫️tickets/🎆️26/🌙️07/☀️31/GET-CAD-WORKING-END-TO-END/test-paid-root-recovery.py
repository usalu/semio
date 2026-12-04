"""🧪 Verify exact paid-root recovery eligibility without starting a watcher."""
import importlib.util
import json
from pathlib import Path
import sqlite3
import tempfile
from types import SimpleNamespace
from unittest.mock import patch
import sys
import unittest

sys.dont_write_bytecode=True
HERE=Path(__file__).resolve().parent
sys.path.insert(0,str(HERE))
spec=importlib.util.spec_from_file_location("recover",HERE/"watch-paid-root-recovery.py")
recover=importlib.util.module_from_spec(spec);spec.loader.exec_module(recover)

def row(file,kind):
 common={"file":file,"mode":"cargo","suite":"cargo-test","seconds":0}
 if kind=="passed":return {**common,"status":"passed","pass":1,"fail":0}
 if kind=="capacity":return {**common,"status":"not-run","notRun":"capacity"}
 if kind=="skipped":return {**common,"status":"skipped"}
 if kind=="failed":return {**common,"status":"failed","pass":1,"fail":1,"error":"assertion failed"}
 tail="[repo cargo] waiting 99s for compiler image headroom: actual wait\n"
 if kind=="hard-deadline":tail="[repo cargo] waiting 71 s for compiler image space: 3.7 GiB free of the 4.0 GiB a compile needs; other compiles or maintenance may still free it\n"
 if kind=="stale":tail+="Finished compiling\n"+"x"*4096
 result={**common,"status":"failed","pass":1 if kind=="executed" else 0,"fail":0,"error":file+" exceeded its deadline of 900 s","tail":tail}
 if kind.startswith("owner") or kind=="other-label":
  duration=900000 if kind=="owner-exec" else 7200001 if kind=="owner-too-large" else 7200000
  label="other" if kind=="other-label" else "test-file-cargo-test"
  result["error"]=f"{label} exceeded its {duration} ms time limit and was stopped"
 if kind in ("owner-omitted","deadline-omitted"):del result["pass"];del result["fail"]
 if kind=="one-sided":del result["pass"]
 if kind=="null-count":result["pass"]=None
 if kind=="bool-count":result["pass"]=False
 return result

class Recovery(unittest.TestCase):
 def test_exact_terminal_and_rows_against_sqlite(self):
  cases=json.loads((HERE/"paid-root-recovery-vectors.json").read_text())
  with sqlite3.connect(":memory:") as db:
   for c in cases:
    rows=[row(recover.CAD,c["cad"]),row(recover.WINDOW,c["window"])]
    doc={"version":1,"status":"passed" if c["terminal"]==0 else "incomplete" if c["terminal"]==3 else "failed","counts":{k:sum(r["status"]==v for r in rows) for k,v in (("passed","passed"),("failed","failed"),("skipped","skipped"),("notRun","not-run"))},"files":rows}
    text="header\n"+json.dumps(doc,ensure_ascii=False,indent=2)+"\n"
    if c.get("duplicateResult"):text+=json.dumps(doc,ensure_ascii=False,indent=2)+"\n"
    text+=f"Paid root and Window Kits phased native exit {c['terminal']}\n"
    if c.get("duplicate"):text+=f"Paid root and Window Kits phased native exit {c['terminal']}\n"
    valid_cad=c["cad"] in ("passed","capacity","deadline","owner","owner-omitted","deadline-omitted","hard-deadline");valid_window=c["window"] in ("passed","capacity","deadline","owner","owner-omitted","deadline-omitted")
    terminal_valid=(c["terminal"]==0 and c["cad"]==c["window"]=="passed") or (c["terminal"]==3 and "capacity" in (c["cad"],c["window"]) and "deadline" not in (c["cad"],c["window"])) or (c["terminal"]==1 and any(x in ("deadline","owner","owner-omitted","deadline-omitted","hard-deadline") for x in (c["cad"],c["window"])))
    accepted,=db.execute("select ? and ? and ? and not ? and not ?",(valid_cad,valid_window,terminal_valid,c.get("duplicate",False),c.get("duplicateResult",False))).fetchone()
    expected=[] if c["want"]=="done" else [recover.CAD] if c["want"]=="cad" else [recover.WINDOW] if c["want"]=="window" else [recover.CAD,recover.WINDOW] if c["want"]=="both" else None
    self.assertEqual(bool(accepted),expected is not None,c["id"])
    self.assertEqual(recover.decide(text),expected,c["id"])
 def test_hard_space_rejects_lookalikes_and_activity(self):
  base=row(recover.CAD,"hard-deadline")
  self.assertEqual(recover.classify(base),"retry")
  for line in ("[repo cargo] waiting 71 s for compiler image space: 3.7 GiB free of the 4.0 GiB a compile needs; other compiles or maintenance may still free it extra","prefix [repo cargo] waiting 71 s for compiler image space: 3.7 GiB free of the 4.0 GiB a compile needs; other compiles or maintenance may still free it","[repo cargo] waiting 71 s for compiler image space: 3.7 GiB free of the 4.0 GiB a compile needs; maybe free it"):
   self.assertEqual(recover.classify({**base,"tail":line}),"refuse")
  self.assertEqual(recover.classify({**base,"tail":base["tail"]+"running 1 test\n"}),"refuse")
  self.assertEqual(recover.classify({**base,"tail":base["tail"]+"x"*2049}),"refuse")

 def test_explicit_runner_lost_proof_and_scheduler(self):
  log="Source snapshot sha256:a39b47ad070f: 10 files\nerror: scheduler lost the job runner; resubmit\nResult is bound to source snapshot sha256:a39b47ad070f (root).\nPaid root and Window Kits phased native exit 1\n"
  self.assertEqual(recover.decide_runner_lost(log),[recover.CAD,recover.WINDOW])
  for bad in (log.replace("a39b47ad070f","000000000000"),log.replace("exit 1","exit 0"),log.replace("error: scheduler","note: scheduler"),log+"error: scheduler lost the job runner; resubmit\n",log.replace("Paid root","{\"version\":1,\"files\":[]}\nPaid root")):
   self.assertIsNone(recover.decide_runner_lost(bad))
  job={"jobId":"67beca27-2223-4847-9faa-8e76f92ea1d7","exit":"runner-lost","key":"test-file "+recover.CAD+"#ed897ace19a2@0f2bb45a6372f31b","tickets":["67beca27-2223-4847-9faa-8e76f92ea1d7"],"atMs":5,"estimateClass":"test-file:cargo-test"}
  witness={"version":1,"observedAtMs":6,"scheduler":job,"originalSha256":"a"*64}
  with sqlite3.connect(":memory:") as db:
   for observed in (witness,{**witness,"scheduler":{**job,"exit":"failed"}},{**witness,"originalSha256":"b"*64}):
    actual=observed["scheduler"]
    expected,=db.execute("select ? = ? and ? = ? and ? = ? and ? = ?",(actual["jobId"],recover.RUNNER_LOST_JOB,actual["exit"],"runner-lost",actual["key"],job["key"],observed["originalSha256"],"a"*64)).fetchone()
    self.assertEqual(recover.runner_lost_scheduler(observed,"a"*64),bool(expected))
  self.assertTrue(recover.runner_lost_scheduler(witness,"a"*64))
  for bad in ({**witness,"originalSha256":"b"*64},{**witness,"scheduler":{**job,"exit":"failed"}},{**witness,"scheduler":{**job,"tickets":[]}}, {**witness,"scheduler":{**job,"key":"unrelated"}}):self.assertFalse(recover.runner_lost_scheduler(bad,"a"*64))


 def test_incomplete_or_wrong_receipt_refuses(self):
  self.assertIsNone(recover.decide("Paid root and Window Kits phased native exit 0\n"))
  self.assertIsNone(recover.decide("{not json}\nPaid root and Window Kits phased native exit 3\n"))

 def test_malformed_and_unproven_deadline_never_retry(self):
  for field,value in (("pass",0),("pass",None),("fail",False)):
   bad=row(recover.CAD,"capacity");bad[field]=value
   self.assertEqual(recover.classify(bad),"refuse")
  bad=row(recover.CAD,"deadline");del bad["pass"]
  self.assertEqual(recover.classify(bad),"refuse")
  bad=row(recover.CAD,"deadline");bad["tail"]+="running 1 test\ntest real ... FAILED\n"
  self.assertEqual(recover.classify(bad),"refuse")
  doc={"version":1,"status":"failed","counts":{"passed":1,"failed":1,"skipped":0,"notRun":0},"files":[{**row(recover.CAD,"deadline"),"file":[]},row(recover.WINDOW,"passed")]}
  self.assertIsNone(recover.decide(json.dumps(doc)+"\nPaid root and Window Kits phased native exit 1\n"))

 def test_original_pass_does_not_launch_or_claim(self):
  with tempfile.TemporaryDirectory(dir=HERE/"🗑️generated") as folder:
   root=Path(folder);original=root/"original.log";claim=root/"once.json";rows=[row(recover.CAD,"passed"),row(recover.WINDOW,"passed")]
   doc={"version":1,"status":"passed","counts":{"passed":2,"failed":0,"skipped":0,"notRun":0},"files":rows}
   original.write_text(json.dumps(doc)+"\nPaid root and Window Kits phased native exit 0\n")
   with patch.object(recover,"GENERATED",root),patch.object(recover,"ORIGINAL",original),patch.object(recover,"CLAIM",claim),patch.object(recover,"alive",return_value=False),patch.object(recover.subprocess,"run") as query,patch.object(recover,"run_owned") as run,patch("sys.argv",["watch","--label","passed"]):
    self.assertEqual(recover.main(),0);query.assert_not_called();run.assert_not_called();self.assertFalse(claim.exists())

 def test_only_eligible_rows_run_once_with_dedicated_receipts(self):
  with tempfile.TemporaryDirectory(dir=HERE/"🗑️generated") as folder:
   root=Path(folder);original=root/"original.log";claim=root/"once.json";rows=[row(recover.CAD,"capacity"),row(recover.WINDOW,"passed")]
   doc={"version":1,"status":"incomplete","counts":{"passed":1,"failed":0,"skipped":0,"notRun":1},"files":rows}
   original.write_text("header\n"+json.dumps(doc,ensure_ascii=False,indent=2)+"\nPaid root and Window Kits phased native exit 3\n")
   calls=[]
   def run(command,env,_log):
    calls.append((command,env["SEMIO_TEST_FILE_OFFLOAD"]))
    result={"version":1,"status":"passed","files":[row(recover.CAD,"passed")]}
    Path(env["SEMIO_TEST_FILE_RESULT"]).write_text(json.dumps(result))
    return 0
   with patch.object(recover,"GENERATED",root),patch.object(recover,"ORIGINAL",original),patch.object(recover,"CLAIM",claim),patch.object(recover,"alive",return_value=False),patch.object(recover,"wait_clear",return_value=True),patch.object(recover.subprocess,"run",return_value=SimpleNamespace(stdout=str(root))),patch.object(recover,"run_owned",side_effect=run):
    with patch("sys.argv",["watch","--label","first"]):self.assertEqual(recover.main(),0)
    with patch("sys.argv",["watch","--label","second"]):self.assertEqual(recover.main(),2)
   self.assertEqual(len(calls),1);self.assertEqual(calls[0][0][-1],recover.CAD);self.assertEqual(calls[0][1],"never")
   self.assertTrue((root/"cad-paid-root-recovery-first-0.log").is_file());self.assertEqual(json.loads(claim.read_text())["files"],[recover.CAD])

 def test_runner_lost_fresh_mode_executes_both_only_after_custody(self):
  import hashlib
  with tempfile.TemporaryDirectory(dir=HERE/"🗑️generated") as folder:
   root=Path(folder);original=root/"original.log";claim=root/"once.json";witness=root/"scheduler.json"
   original.write_text("Source snapshot sha256:a39b47ad070f: 10 files\nerror: scheduler lost the job runner; resubmit\nResult is bound to source snapshot sha256:a39b47ad070f (root).\nPaid root and Window Kits phased native exit 1\n")
   job={"jobId":recover.RUNNER_LOST_JOB,"exit":"runner-lost","key":"test-file "+recover.CAD+"#ed897ace19a2@0f2bb45a6372f31b","tickets":[recover.RUNNER_LOST_JOB],"atMs":5,"estimateClass":"test-file:cargo-test"}
   witness.write_text(json.dumps({"version":1,"observedAtMs":6,"scheduler":job,"originalSha256":hashlib.sha256(original.read_bytes()).hexdigest()}));calls=[]
   def run(command,env,_log):
    calls.append(command[-1]);Path(env["SEMIO_TEST_FILE_RESULT"]).write_text(json.dumps({"version":1,"status":"passed","files":[row(command[-1],"passed")]}));return 0
   with patch.object(recover,"GENERATED",root),patch.object(recover,"ORIGINAL",original),patch.object(recover,"CLAIM",claim),patch.object(recover,"RUNNER_LOST_WITNESS",witness),patch.object(recover,"alive",return_value=False),patch.object(recover,"wait_clear",return_value=True),patch.object(recover.subprocess,"run",return_value=SimpleNamespace(stdout=str(root))),patch.object(recover,"run_owned",side_effect=run),patch("sys.argv",["watch","--label","fresh","--runner-lost","--previous-watcher-pid","79442"]):
    self.assertEqual(recover.main(),0)
   self.assertEqual(calls,[recover.CAD,recover.WINDOW]);self.assertEqual(json.loads(claim.read_text())["mode"],"runner-lost-fresh")

 def test_retry_receipt_requires_nonempty_exact_local_success(self):
  with tempfile.TemporaryDirectory(dir=HERE/"🗑️generated") as folder:
   p=Path(folder)/"result.json"
   for data,expected in [([],False),({"version":1,"status":"passed","files":[row(recover.CAD,"passed")]},True),({"version":1,"status":"passed","files":[{**row(recover.CAD,"passed"),"shared":True}]},False),({"version":1,"status":"passed","files":[{**row(recover.CAD,"passed"),"pass":0}]},False)]:
    p.write_text(json.dumps(data));self.assertEqual(recover.exact_retry_result(p,recover.CAD),expected)

if __name__=="__main__":unittest.main()

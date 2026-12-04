"""🧪️ Refuse zero-exit skipped managed CAD checks."""
import importlib.util
import json
from pathlib import Path
import sqlite3
import tempfile
import sys
import unittest
from unittest.mock import patch
sys.dont_write_bytecode=True
ROOT=Path(__file__).resolve().parent
spec=importlib.util.spec_from_file_location("managed_warm",ROOT/"watch-cad-managed-after-warm.py");subject=importlib.util.module_from_spec(spec);spec.loader.exec_module(subject)

class ManagedWarm(unittest.TestCase):
 def test_exact_named_success_required(self):
  rows=json.loads((ROOT/"cad-managed-after-warm-cases.json").read_text());db=sqlite3.connect(":memory:")
  for row in rows:
   with self.subTest(case=row):
    expected=bool(db.execute("select ? = ?",(row["outcome"],"passed")).fetchone()[0]);self.assertEqual(row["accepted"],expected)
    if row["phase"]=="hub":
     prefix={"passed":"✓","skipped":"↓","unknown":" "}[row["outcome"]];text=prefix+" authenticated CAD root > creates a CAD root and opens the same genesis for two independent authors\n";actual=subject.hub_result_passed(text)
    else:
     status="skipped" if row["outcome"]=="skipped" else "passed";item={"file":subject.SUITE,"mode":"suite","suite":"cad-managed-browser","status":status}
     if row["outcome"]!="shared":item["pass"]=0 if row["outcome"]=="zero" else 1
     actual=subject.browser_result_passed({"version":1,"status":"passed","files":[item]})
    self.assertEqual(actual,expected)
 def test_runner_forwards_gate_and_keeps_attempt_paths_separate(self):
  calls=[]
  class Child:
   def __init__(self,command,**kwargs):
    calls.append((command,kwargs["env"]));kwargs["stdout"].write("✓ authenticated CAD root > creates a CAD root and opens the same genesis for two independent authors\n")
   def __enter__(self):return self
   def __exit__(self,*_):return False
   def wait(self,**_):return 0
  with tempfile.TemporaryDirectory(dir=ROOT/"🗑️generated") as folder,patch.object(subject,"OUTPUT",Path(folder)),patch.object(subject.subprocess,"Popen",Child):
   self.assertEqual(subject.execute("hub-authenticated",dict(subject.PHASES)["hub-authenticated"],lambda _:None,"new-attempt"),0)
   self.assertEqual(calls[0][1]["HUB_CAD_ROOT_E2E"],"1");self.assertTrue((Path(folder)/"new-attempt-hub-authenticated.stdout.log").is_file());self.assertFalse((Path(folder)/"cad-managed-after-warm-hub-authenticated.stdout.log").exists())
 def test_only_hub_receives_cad_gate_and_verbose_reporter(self):
  hub=dict(subject.PHASES)["hub-authenticated"];self.assertIn("--reporter=verbose",hub);self.assertEqual(subject.phase_environment("hub-authenticated",{})["HUB_CAD_ROOT_E2E"],"1");self.assertNotIn("HUB_CAD_ROOT_E2E",subject.phase_environment("browser-managed",{"HUB_CAD_ROOT_E2E":"1"}))
 def test_authenticated_retry_leaves_the_existing_managed_browser_owner_alone(self):
  with tempfile.TemporaryDirectory(dir=ROOT/"🗑️generated") as folder:
   output=Path(folder)
   argv=["watcher","--phase","hub-authenticated","--wait-pid","100","--label","hub-retry"]
   with patch.object(subject,"OUTPUT",output),patch.object(sys,"argv",argv),patch.object(subject.subprocess,"run") as query,patch.object(subject,"wait_ready",return_value=True),patch.object(subject,"execute",return_value=0) as execute:
    query.return_value.stdout=folder
    self.assertEqual(subject.main(),0)
    with sqlite3.connect(":memory:") as db:
     expected=db.execute("select 'hub-authenticated'").fetchall()
    self.assertEqual([(call.args[0],) for call in execute.call_args_list],expected)
    self.assertEqual(execute.call_args.args[1],dict(subject.PHASES)["hub-authenticated"])
    self.assertTrue((output/"cad-managed-after-warm-hub-retry-watch.log").is_file())
 def test_retry_admission_requires_the_failed_original_phase(self):
  phase,command=subject.PHASES[0]
  start=f"Starting {phase}: "+json.dumps(command,ensure_ascii=False)
  birth="Managed watcher PID 87; awaiting [2]"
  with tempfile.TemporaryDirectory(dir=ROOT/"🗑️generated") as folder,sqlite3.connect(":memory:") as db:
   log=Path(folder)/"original.log"
   for exit_code in (None,0,1,101,-9):
    log.write_text(f"{birth}\n{start}\n"+(f"{phase} exit {exit_code}\n" if exit_code is not None else ""))
    expected=db.execute("select case when ?1 is null then 0 when ?1=0 then null else 1 end",(exit_code,)).fetchone()[0]
    with self.subTest(exit=exit_code):
     if expected is None:
      with self.assertRaises(ValueError):subject.failed_predecessor_ready(log,87,phase,command)
     else:self.assertEqual(subject.failed_predecessor_ready(log,87,phase,command),bool(expected))
   with self.assertRaises(ValueError):subject.failed_predecessor_ready(log,88,phase,command)
 def test_retry_uses_the_selected_snapshot_and_original_command(self):
  for (phase,command),mode in zip(subject.PHASES,("digest","on")):
   with self.subTest(phase=phase):
    self.assert_retry_launch(phase,command,mode)
 def test_direct_hub_retry_requires_the_old_failed_owner_and_an_executed_suite(self):
  with tempfile.TemporaryDirectory(dir=ROOT/"🗑️generated") as folder:
   output=Path(folder);original=output/"cad-managed-after-warm-old-watch.log"
   phase,command=subject.PHASES[0];birth="Managed watcher PID 87; awaiting [2]";start=f"Starting {phase}: "+json.dumps(command,ensure_ascii=False)
   original.write_text(f"{birth}\n{start}\n{phase} exit 101\n")
   argv=["watcher","--phase",phase,"--wait-pid","87","--label","direct","--retry-from","old:87","--hub-direct"]
   def ready(pids,_warden,_minimum,_deadline,_say,predecessor):
    self.assertEqual(pids,[87]);return predecessor()
   with patch.object(subject,"OUTPUT",output),patch.object(sys,"argv",argv),patch.object(subject.subprocess,"run") as query,patch.object(subject,"wait_ready",side_effect=ready),patch.object(subject,"execute",return_value=0) as execute:
    query.return_value.stdout=folder
    self.assertEqual(subject.main(),0)
    execute.assert_called_once_with(phase,subject.HUB_DIRECT,unittest.mock.ANY,"cad-managed-after-warm-direct",environment=unittest.mock.ANY)
    env=execute.call_args.kwargs["environment"]
    self.assertEqual(env["SEMIO_BUILD_MODE"],"release")
    self.assertEqual(env["SEMIO_SOURCE_SNAPSHOT_MODE"],"off")
    self.assertNotIn("SEMIO_SOURCE_SNAPSHOT_FRESH",env)
    with self.assertRaises(ValueError):
     original.write_text(f"{birth}\n{start}\n{phase} exit 0\n")
     subject.failed_predecessor_ready(original,87,phase,command)
  for count in (0,1,2):
   item={"file":subject.HUB_DIRECT[-1],"mode":"suite","suite":"authenticated-cad","status":"passed","pass":count}
   with sqlite3.connect(":memory:") as db:
    expected,=db.execute("select ?>0",(count,)).fetchone()
   self.assertEqual(subject.suite_result_passed({"version":1,"status":"passed","files":[item]},subject.HUB_DIRECT[-1],"authenticated-cad"),bool(expected))
 def assert_retry_launch(self,phase,command,mode):
  with tempfile.TemporaryDirectory(dir=ROOT/"🗑️generated") as folder:
   output=Path(folder)
   old=output/"cad-managed-after-warm-old-watch.log"
   old.write_text("Managed watcher PID 87; awaiting [2]\n"+f"Starting {phase}: "+json.dumps(command,ensure_ascii=False)+f"\n{phase} exit 101\n")
   argv=["watcher","--phase",phase,"--wait-pid","100","--label","hub-retry","--retry-from","old:87"]
   def ready(pids,_warden,_minimum,_deadline,_say,predecessor):
    self.assertEqual(pids,[100])
    return predecessor()
   with patch.object(subject,"OUTPUT",output),patch.object(sys,"argv",argv),patch.object(subject.subprocess,"run") as query,patch.object(subject,"wait_ready",side_effect=ready),patch.object(subject,"execute",return_value=0) as execute:
    query.return_value.stdout=folder
    self.assertEqual(subject.main(),0)
    execute.assert_called_once()
    self.assertEqual(execute.call_args.args[:2],(phase,command))
    environment=execute.call_args.kwargs["environment"]
    self.assertEqual(environment["SEMIO_SOURCE_SNAPSHOT_MODE"],mode)
    self.assertEqual(environment["SEMIO_SOURCE_SNAPSHOT_FRESH"],"1")

if __name__=="__main__":unittest.main()

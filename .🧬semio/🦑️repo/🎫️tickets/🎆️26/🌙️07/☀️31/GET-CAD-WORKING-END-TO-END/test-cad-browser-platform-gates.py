"""🧪️ Check platform follow-on gates against the neutral vectors and SQLite."""
import importlib.util
import json
from pathlib import Path
import sqlite3
import sys
import tempfile
from unittest.mock import patch
import unittest
ROOT=Path(__file__).resolve().parent
spec=importlib.util.spec_from_file_location("cad_watch",ROOT/"run-cad-browser-platform-when-ready.py");watch=importlib.util.module_from_spec(spec);spec.loader.exec_module(watch)
class Gates(unittest.TestCase):
 def test_vectors(self):
  rows=json.loads((ROOT/"cad-browser-platform-gates.json").read_text());db=sqlite3.connect(":memory:")
  for row in rows:
   result=watch.gate({"ready":row["ready"],"platform":row["platform"]},row["expected"],row["preflight"]);self.assertEqual(result,row["gate"])
   sql=db.execute("select ? = 1 and ? = ? and ? = ?",(row["ready"],row["platform"],row["expected"],row["preflight"],"Fleet preflight exited 0\n")).fetchone()[0];self.assertEqual(result=="run",bool(sql))
 def test_independent_resume_classification(self):
  rows=json.loads((ROOT/"cad-platform-browser-resume-vectors.json").read_text())
  db=sqlite3.connect(":memory:")
  for row in rows:
   lines=row["text"].splitlines();submissions=sum(line.startswith("Submitting signed browser test: ") for line in lines);last=lines[-1] if lines else ""
   expected=db.execute("select case when ?=0 and ? like 'Readiness/preflight wait ended; no browser submitted' then 'pending' when ?=1 and ? like 'Fleet browser operation exited %; inspect signed result and test counts for browser verdict' then 'completed' else 'invalid' end",(submissions,last,submissions,last)).fetchone()[0]
   self.assertEqual(expected,row["state"],row["id"]);state,_=watch.resume_state(row["text"]);self.assertEqual(state,row["state"],row["id"])
  db.close()
  completed=rows[1]["text"];expired=rows[0]["text"]
  self.assertEqual(watch.resume_selection({"linux":completed,"windows":expired}),({"windows"},{"linux":0}))
  with self.assertRaises(ValueError):watch.resume_selection({"linux":completed,"windows":completed})
  with self.assertRaises(ValueError):watch.resume_selection({"linux":rows[3]["text"],"windows":expired})
 def test_resume_only_dispatches_expired_platform(self):
  with tempfile.TemporaryDirectory(dir=ROOT/"🗑️generated") as folder:
   base=Path(folder);done=base/"cad-platform-linux-x64-fleet-browser.log";pending=base/"cad-platform-win32-x64-fleet-browser.log"
   original="Submitting signed browser test: []\nFleet browser operation exited 0; inspect signed result and test counts for browser verdict\n";done.write_text(original);pending.write_text("Readiness/preflight wait ended; no browser submitted\n")
   class Child:
    def poll(self):return 0
   commands=[]
   def spawn(command,**kwargs):commands.append(command);return Child()
   args=["watch","--origins",str(base),"--wait","1","--resume-unsubmitted"]
   with patch.object(watch,"GENERATED",base),patch.object(watch,"gate",return_value="run"),patch.object(watch.subprocess,"Popen",side_effect=spawn),patch.object(watch.time,"sleep"),patch.object(sys,"argv",args):self.assertEqual(watch.main(),0)
   self.assertEqual(len(commands),1);self.assertEqual(commands[0][commands[0].index("--on")+1],"g1-m05");self.assertEqual(done.read_text(),original)
 def test_ambiguous_submission_never_dispatches(self):
  with tempfile.TemporaryDirectory(dir=ROOT/"🗑️generated") as folder:
   base=Path(folder);(base/"cad-platform-linux-x64-fleet-browser.log").write_text("Submitting signed browser test: []\n");(base/"cad-platform-win32-x64-fleet-browser.log").write_text("Readiness/preflight wait ended; no browser submitted\n")
   with patch.object(watch,"GENERATED",base),patch.object(watch.subprocess,"Popen") as launch,patch.object(sys,"argv",["watch","--origins",str(base),"--resume-unsubmitted"]):
    with self.assertRaises(SystemExit):watch.main()
    launch.assert_not_called()
 def test_retired_unsubmitted_wait_can_be_reclaimed_once(self):
  with tempfile.TemporaryDirectory(dir=ROOT/"🗑️generated") as folder:
   base=Path(folder)
   for worker,(platform,_) in watch.WORKERS.items():
    (base/f"cad-platform-{platform}-fleet-browser.log").write_text(f"Waiting for {worker} native readiness and successful existing preflight; no browser submitted\n")
   args=["watch","--origins",str(base),"--wait","1","--resume-unsubmitted","--retired-owner","53608","--retired-owner","53604"]
   with patch.object(watch,"GENERATED",base),patch.object(watch.subprocess,"Popen") as launch,patch.object(sys,"argv",args),patch.object(watch,"process_state",create=True) as state:
    state.side_effect=lambda pid:"live" if pid==53608 else "absent"
    with self.assertRaises(SystemExit):watch.main()
    launch.assert_not_called()
    original={path:path.read_bytes() for path in base.glob("*.log")}
    state.side_effect=None;state.return_value="absent"
    with patch.object(watch.time,"monotonic",side_effect=[0,2,2]):
     self.assertEqual(watch.main(),3)
    with self.assertRaises(SystemExit):watch.main()
    launch.assert_not_called()
    self.assertTrue(all(path.read_bytes().startswith(data) for path,data in original.items()))
    self.assertEqual(len(list(base.glob("*.owner"))),1)
 def test_expired_generation_is_claimed_once(self):
  with tempfile.TemporaryDirectory(dir=ROOT/"🗑️generated") as folder, sqlite3.connect(":memory:") as db:
   base=Path(folder)
   paths={worker:base/f"{worker}.log" for worker in watch.WORKERS}
   terminal="Readiness/preflight wait ended; no browser submitted\n"
   histories={worker:terminal for worker in paths}
   for path in paths.values():path.write_text(terminal)
   db.execute("create table claims (generation text primary key)")
   generation=json.dumps(histories,sort_keys=True)
   with patch.object(watch,"GENERATED",base):
    first=db.execute("insert or ignore into claims values (?)",(generation,)).rowcount
    self.assertEqual(watch.claim_expired_wait(paths,histories),(set(watch.WORKERS),{}))
    self.assertEqual(first,1)
    self.assertEqual(db.execute("insert or ignore into claims values (?)",(generation,)).rowcount,0)
    with self.assertRaises(FileExistsError):watch.claim_expired_wait(paths,histories)
    key=next(iter(paths));paths[key].write_text(watch.waiting_line(key)+"\n")
    with self.assertRaises(ValueError):watch.claim_expired_wait(paths,{**histories,key:terminal+terminal})
    self.assertEqual(len(list(base.glob("*.owner"))),1)
 def test_budget(self):
  suite={"preparationMs":14400000,"budgetMs":1800000};policy={"capacityWaitMs":900000,"elapsedSlackMs":120000};self.assertEqual(watch.fleet_seconds(suite,policy,{"maximumSeconds":86400}),17220)
  with self.assertRaises(ValueError):watch.fleet_seconds(suite,policy,{"maximumSeconds":17219})
if __name__=="__main__":unittest.main()

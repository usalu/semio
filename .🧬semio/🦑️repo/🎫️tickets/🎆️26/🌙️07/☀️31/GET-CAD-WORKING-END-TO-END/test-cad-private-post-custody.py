"""🧪 Verify private acceptance retains stage and serving custody."""
import importlib.util, json, sqlite3, sys, unittest
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import patch
sys.dont_write_bytecode=True
HERE=Path(__file__).resolve().parent
spec=importlib.util.spec_from_file_location("private_runner", HERE/"run-cad-obj-roundtrip.py")
runner=importlib.util.module_from_spec(spec);spec.loader.exec_module(runner)

class Custody(unittest.TestCase):
 def test_vectors(self):
  rows=json.loads((HERE/"cad-private-post-custody-vectors.json").read_text())
  with sqlite3.connect(":memory:") as db:
   for row in rows:
    with self.subTest(row=row["name"]):
     checks=[]
     def verify(): checks.append(1);return row["served"]
     owner=SimpleNamespace(poll=lambda: None if row["server"]=="live" else 1)
     same=lambda: row["stage"]=="same" and row["reference"]=="same"
     expected,=db.execute("select case when ? != 0 then ? when ? or ? or ? then 2 else ? end",(row["browser"],row["browser"],row["stage"]!="same",row["reference"]!="same",row["server"]!="live",row["served"])).fetchone()
     self.assertEqual(row["exit"],expected)
     self.assertEqual(runner.acceptance_custody(row["browser"],owner,same,verify),expected)
     self.assertEqual(len(checks),row["checks"])

 def test_drift_during_endpoint_check_is_refused(self):
  for kind in ("stage","server"):
   with self.subTest(kind=kind):
    state={"stage":True,"server":True}
    owner=SimpleNamespace(poll=lambda: None if state["server"] else 1)
    def verify(): state[kind]=False;return 0
    self.assertEqual(runner.acceptance_custody(0,owner,lambda:state["stage"],verify),2)

 def test_endpoint_exception_is_refused(self):
  def verify(): raise OSError("endpoint lost")
  self.assertEqual(runner.acceptance_custody(0,SimpleNamespace(poll=lambda:None),lambda:True,verify),2)

if __name__=="__main__":unittest.main()

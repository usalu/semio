"""🧪 Verify after-terminal browser resumption refuses ambiguous ownership."""
import importlib.util,json,sqlite3,sys,unittest
from pathlib import Path
HERE=Path(__file__).resolve().parent;sys.dont_write_bytecode=True;sys.path.insert(0,str(HERE))
spec=importlib.util.spec_from_file_location("expiry",HERE/"watch-cad-platform-browser-expiry.py");expiry=importlib.util.module_from_spec(spec);spec.loader.exec_module(expiry)
class Expiry(unittest.TestCase):
 def test_vectors(self):
  with sqlite3.connect(":memory:") as db:
   for row in json.loads((HERE/"cad-platform-browser-expiry-vectors.json").read_text()):
    marker="Readiness/preflight wait ended; no browser submitted"
    expected,=db.execute("select ? and ? and ? and not ? and not ?",(row["retired"],row["linux"].strip().endswith(marker),row["windows"].strip().endswith(marker),"Submitting signed browser test:" in row["linux"],"Submitting signed browser test:" in row["windows"])).fetchone()
    self.assertEqual(bool(expected),row["eligible"],row["id"]);self.assertEqual(expiry.resume_eligible(row["retired"],[row["linux"],row["windows"]]),row["eligible"],row["id"])
 def test_one_completed_one_expired_is_eligible_without_double_submission(self):
  done="Submitting signed browser test: []\nFleet browser operation exited 0; inspect signed result and test counts for browser verdict\n"
  expired="Readiness/preflight wait ended; no browser submitted\n"
  self.assertTrue(expiry.resume_eligible(True,[done,expired]))
  self.assertFalse(expiry.resume_eligible(True,[done,done]))
  self.assertFalse(expiry.resume_eligible(True,["Submitting signed browser test: []\n",expired]))
  self.assertFalse(expiry.resume_eligible(False,[done,expired]))
 def test_prefight_append_does_not_confuse_browser_gate(self):
  spec=importlib.util.spec_from_file_location("browser",HERE/"run-cad-browser-platform-when-ready.py");browser=importlib.util.module_from_spec(spec);spec.loader.exec_module(browser)
  old="Waiting for readiness\nReadiness wait ended before a test was submitted\n";row={"ready":True,"platform":"linux"}
  self.assertEqual(browser.gate(row,"linux",old),"wait");self.assertEqual(browser.gate(row,"linux",old+"Fleet preflight exited 0\n"),"run");self.assertEqual(browser.gate(row,"linux",old+"Fleet preflight exited 0\nFleet preflight exited 0\n"),"failed")
if __name__=="__main__":unittest.main()

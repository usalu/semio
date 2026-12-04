"""🧪 Verify exact cancelled unsubmitted browser recovery."""
import importlib.util,json,sqlite3,sys,unittest
from pathlib import Path
HERE=Path(__file__).resolve().parent;sys.dont_write_bytecode=True;sys.path.insert(0,str(HERE))
spec=importlib.util.spec_from_file_location("cancel",HERE/"recover-cad-platform-browser-cancel.py");cancel=importlib.util.module_from_spec(spec);spec.loader.exec_module(cancel)
class Cancellation(unittest.TestCase):
 def test_vectors(self):
  with sqlite3.connect(":memory:") as db:
   for row in json.loads((HERE/"cad-platform-browser-cancel-vectors.json").read_text()):
    marker="Process 75746 received SIGTERM from owned execution python (killing process 75730): cancelled Victim created at 1796304775000, sender created at 1796304774000 (ms since the epoch)."
    expected,=db.execute("select ? and (length(?)-length(replace(?,?,'')))/length(?)=1 and (length(?)-length(replace(?,?,'')))/length(?)=1 and ? and ? and instr(?,?)=0 and instr(?,?)=0",(row["retired"],row["evidence"],row["evidence"],marker,marker,row["evidence"],row["evidence"],"Internal error: python stopped: cancelled. (reference 4d009193)","Internal error: python stopped: cancelled. (reference 4d009193)",row["linux"].splitlines()[-1]==cancel.WAIT[0],row["windows"].splitlines()[-1]==cancel.WAIT[1],row["linux"],"Submitting signed browser test: ",row["windows"],"Submitting signed browser test: " )).fetchone()
    self.assertEqual(bool(expected),row["eligible"],row["id"]);self.assertEqual(cancel.eligible(row["retired"],row["evidence"],[row["linux"],row["windows"]]),row["eligible"],row["id"])
if __name__=="__main__":unittest.main()

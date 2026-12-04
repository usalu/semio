"""🧪 Exercise exact successor identity and tracked source drift."""
import importlib.util
import json
from pathlib import Path
import sqlite3
import tempfile
from unittest.mock import patch
import unittest

HERE=Path(__file__).resolve().parent
spec=importlib.util.spec_from_file_location("successor",HERE/"watch-cad-source-successor.py")
subject=importlib.util.module_from_spec(spec);spec.loader.exec_module(subject)

class SuccessorLaw(unittest.TestCase):
 def test_drift_vectors_against_sqlite(self):
  rows=json.loads((HERE/"cad-source-successor-cases.json").read_text())
  with sqlite3.connect(":memory:") as db:
   for row in rows:
    expected,=db.execute("SELECT ?1 <> ?2 AND ?3 = ?4 AND (?5 IS NULL OR ?5 = ?6) AND ?7 = 0",(row["old"],row["live"],row["expected_snapshot"],row["actual_snapshot"],row["expected_digest"],row["actual_digest"],row["active"])).fetchone()
    self.assertEqual(bool(expected),row["accepted"],row["name"])
    self.assertEqual(subject.admitted(row["old"],row["live"],row["expected_snapshot"],row["actual_snapshot"],row["expected_digest"],row["actual_digest"],row["active"]),row["accepted"],row["name"])

 def test_exclusive_claim_prevents_second_producer(self):
  with tempfile.TemporaryDirectory(dir=HERE/"🗑️generated") as folder:
   base=Path(folder); proof={"trackedNow":{"x":"b"},"digest":"b"*64}
   def run(label):
    args=["watch","--predecessor","prior","--label",label,"--snapshot","sha256:"+"a"*64,"--digest","b"*64,"--owner-pid","11","--wrapper-pid","12","--follower-pid","13"]
    with patch("sys.argv",args):return subject.main()
   with patch.object(subject,"GENERATED",base),patch.object(subject,"alive",return_value=False),patch.object(subject,"evidence",return_value=proof),patch.object(subject,"follower_proof",return_value="retired"),patch.object(subject.follower.continuation,"run_owned",return_value=17) as owner:
    self.assertEqual(run("first"),17)
    with self.assertRaises(FileExistsError):run("second")
    self.assertEqual(owner.call_count,1)

 def test_predecessor_browser_requires_exact_owned_terminal(self):
  with tempfile.TemporaryDirectory(dir=HERE/"🗑️generated") as folder:
   base=Path(folder); log=base/"cad-fresh-prior-follower.log"; digest="b"*64
   header='Follower PID 13; awaiting exact warm producer {"warm-owner": 11, "warm-wrapper": 12}'
   launch=f"Verified terminal, frozen witness and component {digest}; starting exactly one private continuation"
   with patch.object(subject,"GENERATED",base):
    for body in ((header,launch),(header,launch,"Private continuation exit 0","Private continuation exit 0"),(header.replace("13","23"),launch,"Private continuation exit 0")):
     log.write_text("\n".join(body)+"\n")
     with self.assertRaises(ValueError):subject.follower_proof("prior",11,12,13,digest)
    log.write_text("\n".join((header,launch,"Private continuation exit 1"))+"\n")
    self.assertRegex(subject.follower_proof("prior",11,12,13,digest),r"^[a-f0-9]{64}$")

 def test_one_private_continuation_after_verified_successor(self):
  with tempfile.TemporaryDirectory(dir=HERE/"🗑️generated") as folder:
   base=Path(folder); proof={"trackedNow":{"x":"b"},"digest":"b"*64}
   snapshot="sha256:"+"a"*64; digest="b"*64
   receipt=base/"component.json";receipt.write_text(json.dumps({"trackedSources":proof["trackedNow"]}))
   calls=[]
   def run(command,output,bound):
    calls.append(command)
    if len(calls)==1:print("CAD fresh owner PID 42; label next",file=output)
    return 0
   args=["watch","--predecessor","prior","--label","next","--snapshot",snapshot,"--owner-pid","11","--wrapper-pid","12","--follower-pid","13"]
   with patch("sys.argv",args),patch.object(subject,"GENERATED",base),patch.object(subject,"alive",return_value=False),patch.object(subject,"evidence",return_value=proof),patch.object(subject,"follower_proof",return_value="retired"),patch.object(subject.follower,"producer_inputs",return_value=(receipt,snapshot,digest)),patch.object(subject.follower.continuation,"require_retired"),patch.object(subject.follower.continuation,"run_owned",side_effect=run):
    self.assertEqual(subject.main(),0)
   self.assertEqual(len(calls),2)
   self.assertIn(str(HERE/"run-cad-fresh-private-continuation.py"),calls[1])
   self.assertIn(digest,calls[1])
   self.assertIn(snapshot,calls[1])

if __name__=="__main__":unittest.main()

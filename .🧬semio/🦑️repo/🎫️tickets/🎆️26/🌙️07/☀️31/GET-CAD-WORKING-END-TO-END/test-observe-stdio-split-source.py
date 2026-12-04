from pathlib import Path
import hashlib,importlib.util,json,sqlite3,tempfile,unittest
from unittest.mock import patch
here=Path(__file__).resolve().parent
spec=importlib.util.spec_from_file_location("observe_stdio",here/"observe-stdio-split-source.py");mod=importlib.util.module_from_spec(spec);spec.loader.exec_module(mod)
class Laws(unittest.TestCase):
 def test_owner_log_binding(self):
  self.assertIsNone(mod.witness_from_log("Owner PID 78856; awaiting [1]\n"))
  with self.assertRaises(ValueError):mod.witness_from_log("Owner PID 1; awaiting []\n")
  with self.assertRaises(ValueError):mod.witness_from_log("Owner PID 78856; awaiting []\nHeld snapshot witness {}\nHeld snapshot witness {}\n")
 def test_neutral_owner_log_vectors(self):
  rows=json.loads((here/"stdio-split-source-observer-vectors.json").read_text());db=sqlite3.connect(":memory:")
  for row in rows:
   oracle=db.execute("select case when instr(?1, char(79,119,110,101,114,32,80,73,68,32,55,56,56,53,54,59,32,97,119,97,105,116,105,110,103,32))<>1 then char(114,101,102,117,115,101,100) when (length(?1)-length(replace(?1,?2,'')))/length(?2)>1 then char(114,101,102,117,115,101,100) when instr(?1,?2)>0 then char(102,111,117,110,100) else char(112,101,110,100,105,110,103) end",(row["log"],"Held snapshot witness ")).fetchone()[0]
   self.assertEqual(oracle,row["result"],row["id"])
   try: result="pending" if mod.witness_from_log(row["log"]) is None else "found"
   except ValueError: result="refused"
   self.assertEqual(result,row["result"],row["id"])
 def test_exact_live_lease_and_all_five_files(self):
  with tempfile.TemporaryDirectory(dir=here/"🗑️generated") as temp:
   root=Path(temp);snapshot=root/"slot";snapshot.mkdir();log=root/"owner.log";log.write_text("x");(root/"slot.lock").mkdir();(root/"slot.lock"/"owner").write_text("19")
   paths=tuple(Path(f"f{n}") for n in range(5));expected={}
   for path in paths:(snapshot/path).write_text(str(path));expected[str(path)]=mod.sha(snapshot/path)
   full="sha256:"+"a"*64;receipt={"digest":full,"consistent":True,"snapshotRoot":str(snapshot),"liveRoot":str(root)};raw=json.dumps(receipt).encode();(root/"slot.receipt.json").write_bytes(raw)
   witness={"sourceRoot":str(snapshot),"fullSnapshot":full,"snapshotReceiptSha256":hashlib.sha256(raw).hexdigest(),"leaseOwner":19};stat=log.stat();identity=(stat.st_dev,stat.st_ino)
   with patch.object(mod,"ROOT",root),patch.object(mod,"LOG",log),patch.object(mod,"PATHS",paths),patch.object(mod,"birth",side_effect=lambda pid: "birth" if pid==mod.OWNER else "lease"):
    self.assertEqual(mod.attest(witness,expected,"birth",identity)["sources"],expected)
    (snapshot/paths[3]).write_text("changed")
    with self.assertRaises(ValueError):mod.attest(witness,expected,"birth",identity)
    (snapshot/paths[3]).write_text(str(paths[3]));(root/"slot.lock"/"owner").write_text("20")
    with self.assertRaises(ValueError):mod.attest(witness,expected,"birth",identity)
  db=sqlite3.connect(":memory:");self.assertEqual(db.execute("select count(*)=5 and count(distinct value)=5 from json_each(?)",(json.dumps([str(p) for p in paths]),)).fetchone()[0],1)
if __name__=="__main__":unittest.main()

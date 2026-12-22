import hashlib
import json
import os
from pathlib import Path
import sqlite3
import tempfile
import unittest
from unittest.mock import patch
from watch_model_proof import model_pair_matches_v1, hub_ready_matches_v1, read_hub_ready_v1, admin_capability_path_v1

ROOT=Path(__file__).parent
CASES=json.loads((ROOT/"🧪️watch-model-proof-cases.json").read_text())["cases"]
EXPECTED="a"*64

def encoded(value):
 return (json.dumps(value,separators=(",",":"),ensure_ascii=False)+"\n").encode()

def sha(value):
 return hashlib.sha256(value).hexdigest()

def model(path,profile,contract=EXPECTED):
 path.mkdir(parents=True)
 receipt={"schema":"semio.plugin.component-receipt/v1","pluginId":"remodel","packageId":"semio:remodel","profile":profile,"target":"wasm32-wasip2","wasmSha256":"b"*64,"wasmBytes":7,"semanticDescriptorSha256":"c"*64,"toolchain":"fixture","sourceTreeDigest":"d"*64,"provenanceSha256":"e"*64}
 sources={"schema":"semio.plugin.component-sources/v1","sourceTreeDigest":"d"*64,"rows":[]}
 identity={"schema":"semio.host-guest-contract-identity/v1","digest":contract}
 data=[encoded(receipt),encoded(sources),encoded(identity)]
 generation=sha(json.dumps([*(sha(x) for x in data),None,None],separators=(",",":")).encode())[:24]
 dest=path/generation;dest.mkdir()
 for name,value in zip(["🧾️receipt.json","🧾️sources.json","semio-host-guest-contract.json"],data): (dest/name).write_bytes(value)
 (dest/"📦️component.wasm").write_bytes(b"fixture")
 (path/"head.json").write_bytes(encoded({"version":1,"generation":generation,"previous":[]}))
 return receipt,sources,data[0]

class ProofTest(unittest.TestCase):
 def test_model_fixture_and_sqlite_oracle(self):
  with sqlite3.connect(":memory:") as db:
   for row in CASES:
    with self.subTest(row=row["id"]),tempfile.TemporaryDirectory(dir=os.environ["SEMIO_TEST_ARTIFACT_DIR"]) as d:
     root=Path(d);proto=root/"p";release=root/"r";browser=root/"browser";browser.mkdir()
     receipt,sources,raw=model(proto,"prototype",EXPECTED if row["proto"] else "f"*64);model(release,"release",EXPECTED if row["release"] else "f"*64)
     if not row["browser"]:receipt["wasmSha256"]="f"*64
     (browser/"🧾️receipt.json").write_bytes(encoded(receipt));(browser/"🧾️sources.json").write_bytes(encoded(sources));(browser/"🧾️transpile.json").write_bytes(encoded({"profile":"prototype","componentReceiptSha256":sha(raw),"rawComponentSha256":"b"*64}))
     def after():
      if not row["stable"]:(proto/"head.json").write_bytes(encoded({"version":1,"generation":"f"*24,"previous":[]}))
     actual=model_pair_matches_v1(proto,browser,EXPECTED,release,after)
     oracle=bool(db.execute("select ? and ? and ? and ?",(row["proto"],row["release"],row["browser"],row["stable"])).fetchone()[0]);self.assertEqual(actual,oracle)
 def test_source_and_head_are_bound_and_optional_release_is_optional(self):
  with tempfile.TemporaryDirectory(dir=os.environ["SEMIO_TEST_ARTIFACT_DIR"]) as d:
   root=Path(d);proto=root/"p";browser=root/"b";browser.mkdir();receipt,sources,raw=model(proto,"prototype")
   (browser/"🧾️receipt.json").write_bytes(encoded(receipt));(browser/"🧾️sources.json").write_bytes(encoded(sources));(browser/"🧾️transpile.json").write_bytes(encoded({"profile":"prototype","componentReceiptSha256":sha(raw),"rawComponentSha256":"b"*64}))
   self.assertTrue(model_pair_matches_v1(proto,browser,EXPECTED))
   sources["rows"]=[["foreign","f"*64]];(browser/"🧾️sources.json").write_bytes(encoded(sources))
   self.assertFalse(model_pair_matches_v1(proto,browser,EXPECTED))
   (browser/"🧾️sources.json").write_bytes(encoded({"schema":"semio.plugin.component-sources/v1","sourceTreeDigest":"d"*64,"rows":[]}))
   head=json.loads((proto/"head.json").read_text());head["generation"]="f"*24;(proto/"head.json").write_bytes(encoded(head))
   self.assertFalse(model_pair_matches_v1(proto,browser,EXPECTED))
 def test_symlink_head_refused(self):
  with tempfile.TemporaryDirectory(dir=os.environ["SEMIO_TEST_ARTIFACT_DIR"]) as d:
   root=Path(d);proto=root/"p";browser=root/"b";browser.mkdir();receipt,sources,raw=model(proto,"prototype")
   (browser/"🧾️receipt.json").write_bytes(encoded(receipt));(browser/"🧾️sources.json").write_bytes(encoded(sources));(browser/"🧾️transpile.json").write_bytes(encoded({"profile":"prototype","componentReceiptSha256":sha(raw),"rawComponentSha256":"b"*64}))
   self.assertTrue(model_pair_matches_v1(proto,browser,EXPECTED))
   target=proto/"alternate.json";(proto/"head.json").rename(target)
   try:(proto/"head.json").symlink_to(target.name)
   except (OSError,NotImplementedError):self.skipTest("symlinks unavailable")
   self.assertFalse(model_pair_matches_v1(proto,browser,EXPECTED))
 def test_ready_receipt_closed_and_exact(self):
  with tempfile.TemporaryDirectory(dir=os.environ["SEMIO_TEST_ARTIFACT_DIR"]) as d:
   path=Path(d)/"hub.log";row={"version":1,"pid":42,"runId":"c"*32,"sourceDigest":"d"*64,"origin":"http://127.0.0.1:8787","binaryPath":str(Path(d)/"hub"),"dataRoot":str(Path(d)/"data")}
   path.write_text("[dev-local-hub] owned ready "+json.dumps(row)+"\n");self.assertTrue(hub_ready_matches_v1(path,"d"*64));self.assertFalse(hub_ready_matches_v1(path,"e"*64))
   for field,bad in [("origin","http://127.0.0.1:8788"),("runId","invalid"),("pid",True),("binaryPath","relative")]:
    with self.subTest(field=field):
     invalid={**row,field:bad};path.write_text("[dev-local-hub] owned ready "+json.dumps(invalid)+"\n");self.assertFalse(hub_ready_matches_v1(path,"d"*64))
   row["extra"]=True;path.write_text("[dev-local-hub] owned ready "+json.dumps(row)+"\n");self.assertFalse(hub_ready_matches_v1(path,"d"*64))
 def test_matched_ready_capability_is_regular_and_never_read(self):
  with tempfile.TemporaryDirectory(dir=os.environ["SEMIO_TEST_ARTIFACT_DIR"]) as d:
   root=Path(d);data=root/"data";data.mkdir();cap=data/"admin-capability.json";log=root/"hub.log"
   row={"version":1,"pid":42,"runId":"c"*32,"sourceDigest":"d"*64,"origin":"http://127.0.0.1:8787","binaryPath":str(root/"hub"),"dataRoot":str(data)}
   log.write_text("[dev-local-hub] owned ready "+json.dumps(row)+"\n")
   self.assertEqual(read_hub_ready_v1(log,"d"*64),row)
   self.assertIsNone(admin_capability_path_v1(row))
   cap.write_text("secret fixture")
   with patch.object(Path,"read_bytes",side_effect=AssertionError("credential read")),patch.object(Path,"open",side_effect=AssertionError("credential opened")):
    self.assertEqual(admin_capability_path_v1(row),cap)
   cap.unlink();cap.mkdir();self.assertIsNone(admin_capability_path_v1(row));cap.rmdir()
   other=root/"other";other.write_text("secret fixture")
   try:cap.symlink_to(other)
   except (OSError,NotImplementedError):return
   self.assertIsNone(admin_capability_path_v1(row))
if __name__=="__main__":unittest.main()

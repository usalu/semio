"""🧪️ Compare the real Cargo stream parser with independent SQLite sequence checks."""
import importlib.util
import json
from pathlib import Path
import sqlite3
import tempfile
from unittest.mock import patch
import unittest
ROOT=Path(__file__).resolve().parent
spec=importlib.util.spec_from_file_location("cad_component",ROOT/"run-cad-obj-component.py");module=importlib.util.module_from_spec(spec);spec.loader.exec_module(module)
class Sequence(unittest.TestCase):
 def test_cases(self):
  fixture=json.loads((ROOT/"cad-component-cargo-sequence.json").read_text());db=sqlite3.connect(":memory:");manifest=Path("/snapshot")/module.COMPONENT_MANIFEST
  for row in fixture["cases"]:
   lines=["Source snapshot sha256:123456789abc: 1 files. This run reads only the snapshot\n"]
   for event in row["events"]:
    if event in ("target","foreign","other"):
     obj={"reason":"compiler-artifact","manifest_path":str(Path("/foreign")/module.COMPONENT_MANIFEST if event=="foreign" else manifest),"target":{"name":"other" if event=="other" else module.COMPONENT_TARGET,"kind":["cdylib"]},"filenames":["/out/"+module.COMPONENT_TARGET+".wasm"]}
    else:obj={"reason":"build-finished","success":event=="success"}
    lines.append(json.dumps(obj)+"\n")
   try:snapshot,artifact,complete=module.read_build(lines,manifest);actual=snapshot=="sha256:123456789abc" and artifact is not None and complete
   except RuntimeError:actual=False
   expected=bool(db.execute("select ? = ?",(",".join(row["events"]),"target,success")).fetchone()[0]);self.assertEqual(row["accepted"],expected,row["name"]);self.assertEqual(actual,expected,row["name"])
 def test_existing_recovery_receipt_must_match_component_and_witness(self):
  cases=json.loads((ROOT/"cad-recovery-receipt-cases.json").read_text());db=sqlite3.connect(":memory:")
  with tempfile.TemporaryDirectory(dir=ROOT/"🗑️generated") as directory:
   base=Path(directory);artifact=base/"component.wasm";artifact.write_bytes(b"component");witness=base/"witness.json";witness.write_text("source");receipt=base/"receipt.json";tracked={Path("input.rs"):"a"*64}
   for row in cases:
    record={"snapshot":"sha256:123456789abc","component":str(artifact.resolve()),"sha256":module.digest(artifact) if row["component"]=="same" else "b"*64,"size":artifact.stat().st_size,"trackedSources":{"input.rs":"a"*64},"sourceWitness":{"file":witness.name,"sha256":module.digest(witness) if row["witness"]=="same" else "c"*64}}
    receipt.write_text(json.dumps(record))
    expected=bool(db.execute("select ? = ? and ? = ?",(row["component"],"same",row["witness"],"same")).fetchone()[0]);self.assertEqual(row["accepted"],expected)
    with patch.object(module,"RECEIPT",receipt):
     if expected:module.ensure_frozen_component_receipt("sha256:123456789abc",artifact,tracked,witness)
     else:
      with self.assertRaisesRegex(RuntimeError,"existing component receipt"):module.ensure_frozen_component_receipt("sha256:123456789abc",artifact,tracked,witness)
    self.assertEqual(json.loads(receipt.read_text()),record)
 def test_normal_path_refuses_other_manifest_shape(self):
  lines=["Source snapshot sha256:123456789abc: 1 files. This run reads only the snapshot\n",json.dumps({"reason":"compiler-artifact","manifest_path":"/other/Cargo.toml","target":{"name":module.COMPONENT_TARGET,"kind":["cdylib"]},"filenames":["/out/"+module.COMPONENT_TARGET+".wasm"]})+"\n",json.dumps({"reason":"build-finished","success":True})+"\n"]
  with self.assertRaisesRegex(RuntimeError,"different manifest"):module.read_build(lines)
if __name__=="__main__":unittest.main()

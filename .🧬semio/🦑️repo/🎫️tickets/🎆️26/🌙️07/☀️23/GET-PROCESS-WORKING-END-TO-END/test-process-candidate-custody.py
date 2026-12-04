"""🧪 Exercise candidate custody and exact test accounting without compiling."""
import importlib.util
import hashlib
import tempfile
from unittest.mock import patch
import json
from pathlib import Path
import unittest

TICKET = Path(__file__).parent
SPEC = importlib.util.spec_from_file_location("process_candidate_custody", TICKET / "run-process-candidate-cold.py")
C = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(C)
FIXTURE = json.loads((TICKET / "process-candidate-custody.fixture.json").read_text())

class CandidateCustodyTest(unittest.TestCase):
 def test_shared_tamper_vectors(self):
  for case in FIXTURE["cases"]:
   with self.subTest(case=case["name"]):
    identity = FIXTURE["identity"]
    row = {"status":"published status=0", "source":identity["source"], "provenance":identity["provenance"], "receiptWasm":identity["wasm"], "wasm":identity["wasm"], "stagedWasm":identity["wasm"], "receiptDescriptor":identity["descriptor"], "descriptor":identity["descriptor"]}
    if case["field"]: row[case["field"]] = "tampered"
    self.assertEqual(C.custody_matches(row,identity), case["accepted"])
 def test_empty_status_is_not_a_terminal(self):
  with tempfile.TemporaryDirectory(dir=TICKET / "🗑️generated") as folder:
   root=Path(folder);(root / "candidate.status").write_text("")
   with patch.object(C,"GENERATED",root): self.assertIsNone(C.identity("candidate"))

 def test_failed_publication_controller_stops_wait(self):
  with tempfile.TemporaryDirectory(dir=TICKET / "🗑️generated") as folder:
   root=Path(folder);(root / "candidate-controller.status").write_text("source status=1\n")
   with patch.object(C,"GENERATED",root):
    with self.assertRaisesRegex(ValueError,"controller terminated"):
     C.wait_for_publication("candidate",10)

 def test_pair_published_between_the_receipt_and_controller_reads(self):
  with tempfile.TemporaryDirectory(dir=TICKET / "🗑️generated") as folder:
   root = Path(folder)
   identities = {"process": ["a"*64, "b"*64], "robotic": ["c"*64, "d"*64]}
   read_identity = C.identity
   def read_after_publication_starts(tag):
    result = read_identity(tag)
    if result is None:
     for name, pair in identities.items():
      (root / f"{tag}-{name}-identity.value").write_text(" ".join(pair))
     (root / f"{tag}.status").write_text("published status=0")
     (root / f"{tag}-controller.status").write_text("grouped-firefox status=1")
    return result
   with patch.object(C,"GENERATED",root), patch.object(C,"identity",side_effect=read_after_publication_starts):
    self.assertEqual(C.wait_for_publication("candidate",10), identities)

 def test_real_file_tampering_is_rejected(self):
  with tempfile.TemporaryDirectory(dir=TICKET / "🗑️generated") as folder:
   root=Path(folder); deployed=root / "process"; deployed.mkdir(); wasm=root / "wasm"; staged=root / "staged"; descriptor=deployed / "🛂️.descriptor.semio"
   wasm.write_bytes(b"component"); staged.write_bytes(b"component"); descriptor.write_bytes(b"descriptor")
   wh=hashlib.sha256(b"component").hexdigest(); dh=hashlib.sha256(b"descriptor").hexdigest(); ph="b"*64; source="sha256:"+"d"*64
   record={"schema":"semio.plugin.component-receipt/v1","pluginId":"process","packageId":"semio:process","target":"wasm32-wasip2","profile":"prototype","wasmSha256":wh,"wasmBytes":len(b"component"),"semanticDescriptorSha256":dh,"provenanceSha256":ph}
   (deployed / "🧾️receipt.json").write_text(json.dumps(record))
   identities={"process":[wh,ph],"robotic":["1"*64,"2"*64]}; expected={"wasm":wh,"descriptor":dh,"provenance":ph,"source":source}
   with patch.object(C,"PUBLISHED",deployed), patch.object(C,"WASM",wasm), patch.object(C,"identity",return_value=identities), patch.object(C,"source_digest",return_value=source), patch.object(C.subprocess,"run"):
    C.verify("candidate","source",identities,expected,staged,{})
    for path in (wasm,staged,descriptor):
     original=path.read_bytes();path.write_bytes(original+b"tampered")
     with self.assertRaises(ValueError): C.verify("candidate","source",identities,expected,staged,{})
     path.write_bytes(original)

 def test_only_exact_snapshot_bound_result(self):
  laws=C.LAWS
  rows=[f"test {law} ... ok" for law in laws]
  terminal="test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out"
  bound="Result is bound to source snapshot sha256:a40aac025ec0 (root)."
  def output(*lines):
   return "\n".join(("running 2 tests",*lines,terminal))
  valid=output(*rows,bound)
  self.assertEqual(C.exact_law_snapshot(valid),"a40aac025ec0")
  self.assertEqual(C.exact_law_snapshot(output(*reversed(rows),bound)),"a40aac025ec0")
  period="Waiting in the scheduler writer queue, position 2; no holder record available"
  interleaved=rows[0].removesuffix("ok")+period+"\nok"
  self.assertEqual(C.exact_law_snapshot(output(interleaved,rows[1],bound)),"a40aac025ec0")
  self.assertIsNone(C.exact_law_snapshot(output(interleaved.replace(period,"Unexpected compiler error"),rows[1],bound)))
  for text in (output(*rows),output(*rows,bound,bound),output(rows[0],rows[0],bound),
               output(*rows,"test extra ... ok",bound),valid.replace(" ... ok"," ... FAILED"),
               valid.replace("running 2 tests","running 0 tests"),valid.replace("2 passed","0 passed")):
   self.assertIsNone(C.exact_law_snapshot(text))

 def test_cold_laws_use_one_managed_command(self):
  with tempfile.TemporaryDirectory(dir=TICKET / "🗑️generated") as folder:
   log=Path(folder)/"run.log"
   def launch(command,cwd,env,stdout,stderr):
    self.assertEqual(command[:2],["repo","cargo"])
    self.assertIn("--locked",command)
    self.assertIn("--ignored",command)
    self.assertEqual(command.count("test"),1)
    self.assertEqual(set(env["SEMIO_CARGO_RUNTIME_INPUTS"].split(",")),{
     "SEMIO_PROCESS_COMPONENT_WASM","SEMIO_PROCESS_COMPONENT_SHA256","SEMIO_PROCESS_DESCRIPTOR_SHA256"})
    self.assertEqual(env["SEMIO_SOURCE_SNAPSHOT_FRESH"],"1")
    self.assertEqual(env["SEMIO_PROCESS_COMPONENT_WASM"],"/retained/component.wasm")
    lines=["running 2 tests",*(f"test {law} ... ok" for law in C.LAWS),
           "test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out",
           "Result is bound to source snapshot sha256:a40aac025ec0 (root)."]
    stdout.write(("\n".join(lines)+"\n").encode())
    stdout.flush()
    return type("Child",(),{"wait":lambda _self,timeout:0})()
   with patch.object(C.subprocess,"Popen",side_effect=launch) as child:
    self.assertEqual(C.run_laws({"SEMIO_PROCESS_COMPONENT_WASM":"/retained/component.wasm"},log,30),"a40aac025ec0")
    child.assert_called_once()


if __name__ == "__main__": unittest.main()

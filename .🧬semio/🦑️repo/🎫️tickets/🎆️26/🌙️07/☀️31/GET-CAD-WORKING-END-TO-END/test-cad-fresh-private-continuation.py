"""🧪️ Unit laws for fresh private receipt custody and serial orchestration."""
import hashlib
import importlib.util
import sys
sys.dont_write_bytecode=True
import json
from pathlib import Path
import sqlite3
import tempfile
import unittest
from unittest.mock import patch

ROOT=Path(__file__).resolve().parent
spec=importlib.util.spec_from_file_location("fresh_private",ROOT/"run-cad-fresh-private-continuation.py");subject=importlib.util.module_from_spec(spec);spec.loader.exec_module(subject)

class FreshPrivate(unittest.TestCase):
 def make(self,base):
  artifact=base/"component.wasm";artifact.write_bytes(b"fresh component");digest=hashlib.sha256(artifact.read_bytes()).hexdigest();snapshot="sha256:"+"a"*64;short=snapshot[:19];tracked={path:chr(98+i)*64 for i,path in enumerate(sorted(subject.TRACKED_SOURCES))};witness=base/"cad-fresh-test-source-witness.json";witness.write_text(json.dumps({"snapshot":short,"fullSnapshot":snapshot,"sourceRoot":str(base/"source"),"leaseOwner":7,"snapshotReceiptSha256":"d"*64,"trackedSources":tracked}));receipt=base/"cad-fresh-test-receipt.json";receipt.write_text(json.dumps({"snapshot":short,"sha256":digest,"component":str(artifact),"size":artifact.stat().st_size,"trackedSources":tracked,"sourceWitness":{"file":witness.name,"sha256":hashlib.sha256(witness.read_bytes()).hexdigest()}}));manifest=base/"source"/subject.owner.COMPONENT_MANIFEST;events=[f"Source snapshot {short}: 1 files. This run reads only the snapshot\n",json.dumps({"reason":"compiler-artifact","manifest_path":str(manifest),"target":{"name":"semio_hub_cad_component","kind":["cdylib"]},"filenames":[str(artifact.with_name("semio_hub_cad_component.wasm"))]})+"\n",json.dumps({"reason":"build-finished","success":True})+"\n","repo cargo exit 0\n"];target=artifact.with_name("semio_hub_cad_component.wasm");artifact.rename(target);artifact=target;row=json.loads(receipt.read_text());row["component"]=str(artifact);receipt.write_text(json.dumps(row));(base/"cad-fresh-test.log").write_text("".join(events));return artifact,receipt,witness,snapshot,digest
 def test_exact_fresh_custody_and_tampering(self):
  rows=json.loads((ROOT/"cad-fresh-continuation-cases.json").read_text());db=sqlite3.connect(":memory:")
  for case in rows:
   with self.subTest(case=case),tempfile.TemporaryDirectory(dir=ROOT/"🗑️generated") as folder:
    base=Path(folder);artifact,receipt,witness,snapshot,digest=self.make(base);expected=bool(db.execute("select ? = ?",(case["tamper"],"none")).fetchone()[0]);self.assertEqual(case["accepted"],expected)
    if case["tamper"]=="snapshot":snapshot="sha256:"+"e"*64
    if case["tamper"]=="component":artifact.write_bytes(b"changed")
    if case["tamper"]=="witness":witness.write_text("{}")
    if case["tamper"]=="digest":digest="f"*64
    if case["tamper"]=="cargo-failure":
     log=base/"cad-fresh-test.log";log.write_text(log.read_text().replace("repo cargo exit 0","repo cargo exit 1"))
    with patch.object(subject,"GENERATED",base):
     if expected:self.assertEqual(subject.verified_receipt(receipt,snapshot,digest)["sha256"],digest)
     else:
      with self.assertRaises((ValueError,RuntimeError)):subject.verified_receipt(receipt,snapshot,digest)
 def test_wrong_tracked_sources_are_refused_even_when_witness_matches(self):
  with tempfile.TemporaryDirectory(dir=ROOT/"🗑️generated") as folder:
   base=Path(folder);artifact,receipt,witness,snapshot,digest=self.make(base);row=json.loads(receipt.read_text());w=json.loads(witness.read_text());row["trackedSources"]={"wrong.rs":"b"*64,"other.rs":"c"*64};w["trackedSources"]=row["trackedSources"];witness.write_text(json.dumps(w));row["sourceWitness"]["sha256"]=hashlib.sha256(witness.read_bytes()).hexdigest();receipt.write_text(json.dumps(row))
   with patch.object(subject,"GENERATED",base):
    with self.assertRaisesRegex(ValueError,"corrective sources"):subject.verified_receipt(receipt,snapshot,digest)
 def test_stage_owner_must_match_private_directory(self):
  with tempfile.TemporaryDirectory(dir=ROOT/"🗑️generated") as folder:
   base=Path(folder);private=base/"private-a";private.mkdir();trans=private/"transpiled";trans.mkdir();instance=private/"instance.json";other=str(base/"instances"/"different"/"cad");instance.write_text(json.dumps({"version":1,"digest":"d","snapshot":"sha256:a","instanceRoot":other,"transpiled":str(trans),"environment":{"SEMIO_DEV_SERVE_INSTANCE_ROOT":other,"S_DATA_DIR":str(base/"data"),"SEMIO_VITE_CACHE_DIRECTORY":str(base/"vite")}}))
   with patch.object(subject,"GENERATED",base):
    with self.assertRaisesRegex(ValueError,"private roots"):subject.verified_stage(instance,{"snapshot":"sha256:a"},"d")
 def test_valid_but_changed_producer_evidence_is_refused(self):
  for changed in ("receipt","build-log"):
   with self.subTest(changed=changed),tempfile.TemporaryDirectory(dir=ROOT/"🗑️generated") as folder:
    base=Path(folder);artifact,receipt,witness,snapshot,digest=self.make(base)
    with patch.object(subject,"GENERATED",base):
     subject.verified_receipt(receipt,snapshot,digest);proof=subject.proof_hashes(receipt)
     if changed=="receipt":
      row=json.loads(receipt.read_text());row["extra"]="changed";receipt.write_text(json.dumps(row))
     else:
      log=base/"cad-fresh-test.log";log.write_text(log.read_text()+"non-terminal diagnostics\n")
     with self.assertRaisesRegex(ValueError,"producer evidence changed"):subject.require_bound(receipt,snapshot,digest,proof)
 def test_valid_but_changed_stage_receipt_is_refused(self):
  with tempfile.TemporaryDirectory(dir=ROOT/"🗑️generated") as folder:
   base=Path(folder);artifact,receipt,witness,snapshot,digest=self.make(base);private=base/"private-a";private.mkdir();trans=private/"transpiled";trans.mkdir();instance=private/"instance.json";location=str(base/"instances"/"a"/"cad");stage={"version":1,"digest":digest,"snapshot":snapshot[:19],"instanceRoot":location,"transpiled":str(trans),"environment":{"SEMIO_DEV_SERVE_INSTANCE_ROOT":location,"S_DATA_DIR":str(base/"data"),"SEMIO_VITE_CACHE_DIRECTORY":str(base/"vite")}};instance.write_text(json.dumps(stage))
   with patch.object(subject,"GENERATED",base):
    proof=subject.proof_hashes(receipt);original=subject.sha(instance);stage["environment"]["S_DATA_DIR"]=str(base/"other-data");instance.write_text(json.dumps(stage))
    with self.assertRaisesRegex(ValueError,"stage receipt changed"):subject.require_bound(receipt,snapshot,digest,proof,instance,original)
 def test_follower_requires_successful_owner_and_terminal(self):
  follow_spec=importlib.util.spec_from_file_location("fresh_follower",ROOT/"watch-cad-fresh-after-warden-137.py");follower=importlib.util.module_from_spec(follow_spec);follow_spec.loader.exec_module(follower)
  with tempfile.TemporaryDirectory(dir=ROOT/"🗑️generated") as folder:
   base=Path(folder);artifact,receipt,witness,snapshot,digest=self.make(base);driver=base/"cad-fresh-test-driver.log";driver.write_text("Warm CAD owner PID 123; verified predecessor exit 137 and no live predecessor owner\nCAD component produced %s %s\n"%(digest,receipt))
   with patch.object(follower,"GENERATED",base),patch.object(follower.continuation,"GENERATED",base):
    self.assertEqual(follower.producer_inputs("test",123),(receipt,snapshot,digest))
    with self.assertRaisesRegex(ValueError,"owner does not match"):follower.producer_inputs("test",124)
    driver.write_text("Warm CAD owner PID 123; verified predecessor exit 137 and no live predecessor owner\n")
    with self.assertRaisesRegex(ValueError,"successful receipt"):follower.producer_inputs("test",123)
    driver.write_text("Warm CAD owner PID 123; verified predecessor exit 137 and no live predecessor owner\nCAD component produced %s %s\n"%(digest,receipt));log=base/"cad-fresh-test.log";log.write_text(log.read_text().replace("repo cargo exit 0","repo cargo exit 137"))
    with self.assertRaisesRegex(ValueError,"Cargo terminal"):follower.producer_inputs("test",123)
 def test_follower_binds_normal_owner_label_and_rejects_mixed_headers(self):
  follow_spec=importlib.util.spec_from_file_location("fresh_follower",ROOT/"watch-cad-fresh-after-warden-137.py");follower=importlib.util.module_from_spec(follow_spec);follow_spec.loader.exec_module(follower)
  cases=json.loads((ROOT/"cad-fresh-owner-header-cases.json").read_text())
  with sqlite3.connect(":memory:") as db:
   for case in cases:
    with self.subTest(case=case),tempfile.TemporaryDirectory(dir=ROOT/"🗑️generated") as folder:
     base=Path(folder);artifact,receipt,witness,snapshot,digest=self.make(base);driver=base/"cad-fresh-test-driver.log";driver.write_text(case["header"].replace("{receipt}",str(receipt)).replace("{digest}",digest)+"\n")
     valid,=db.execute("SELECT ? IN ('normal','warm-old','warm-resource')",(case["kind"],)).fetchone();self.assertEqual(bool(valid),case["accepted"])
     with patch.object(follower,"GENERATED",base),patch.object(follower.continuation,"GENERATED",base):
      if valid:self.assertEqual(follower.producer_inputs("test",123),(receipt,snapshot,digest))
      else:
       with self.assertRaises(ValueError):follower.producer_inputs("test",123)

 def test_follower_uses_only_the_explicit_attempt_and_owners(self):
  follow_spec=importlib.util.spec_from_file_location("fresh_follower",ROOT/"watch-cad-fresh-after-warden-137.py");follower=importlib.util.module_from_spec(follow_spec);follow_spec.loader.exec_module(follower)
  cases=json.loads((ROOT/"cad-fresh-follower-cases.json").read_text())
  with sqlite3.connect(":memory:") as oracle:
   for case in cases:
    with self.subTest(case=case),tempfile.TemporaryDirectory(dir=ROOT/"🗑️generated") as folder:
     base=Path(folder);label=case["label"];owner,wrapper=case["owner"],case["wrapper"]
     accepted,=oracle.execute("select length(?1) between 1 and 32 and ?1 not glob '*[^a-z0-9-]*' and ?2>0 and ?3>0 and ?2<>?3",(label,owner,wrapper)).fetchone()
     self.assertEqual(bool(accepted),case["accepted"])
     args=["follower","--label",label,"--owner-pid",str(owner),"--wrapper-pid",str(wrapper)]
     receipt=base/f"cad-fresh-{label}-receipt.json";snapshot="sha256:"+"a"*64;digest="b"*64
     with patch.object(follower,"GENERATED",base),patch.object(follower,"producer_inputs",return_value=(receipt,snapshot,digest)) as inputs,patch.object(follower.continuation,"alive",return_value=False) as alive,patch.object(follower.continuation,"require_retired"),patch.object(follower.continuation,"run_owned",return_value=0) as run,patch("sys.argv",args):
      if not accepted:
       with self.assertRaises(SystemExit):follower.main()
       run.assert_not_called();continue
      self.assertEqual(follower.main(),0)
      inputs.assert_called_once_with(label,owner)
      self.assertEqual([x.args[0] for x in alive.call_args_list],[owner,wrapper])
      command=run.call_args.args[0]
      self.assertEqual(command[command.index("--label")+1],label)
      self.assertEqual(Path(command[command.index("--receipt")+1]),receipt)
      self.assertEqual(Path(command[command.index("--stage-log")+1]),base/f"cad-fresh-{label}-private-stage.log")
 def test_live_prior_owner_refuses(self):
  with patch.object(subject,"alive",side_effect=lambda pid:pid==17):
   with self.assertRaisesRegex(RuntimeError,"still live"):subject.require_retired({"old":17})
 def test_stage_and_all_four_journeys_are_ordered(self):
  with tempfile.TemporaryDirectory(dir=ROOT/"🗑️generated") as folder:
   base=Path(folder);artifact,receipt,witness,snapshot,digest=self.make(base);private=base/"private-test";private.mkdir();trans=private/"transpiled";trans.mkdir();instance=private/"instance.json";instance_root=str(base/"instances"/"test"/"cad");instance.write_text(json.dumps({"version":1,"digest":digest,"snapshot":snapshot[:19],"instanceRoot":instance_root,"transpiled":str(trans),"environment":{"SEMIO_DEV_SERVE_INSTANCE_ROOT":instance_root,"S_DATA_DIR":str(base/"data"),"SEMIO_VITE_CACHE_DIRECTORY":str(base/"vite")}}));stage=base/"cad-fresh-test-private-stage.log";commands=[]
   def run(command,log,timeout=subject.LIMIT_SECONDS):
    commands.append(command)
    if "--receipt" in command:print("Prepared private CAD instance",instance,file=log,flush=True)
    return 1 if "--journey" in command and command[command.index("--journey")+1]=="obj-roundtrip" else 0
   args=["fresh","--receipt",str(receipt),"--snapshot",snapshot,"--digest",digest,"--stage-log",str(stage),"--label","test"]
   with patch.object(subject,"GENERATED",base),patch.object(subject,"require_retired"),patch.object(subject,"run_owned",side_effect=run),patch("sys.argv",args):self.assertEqual(subject.main(),2)
   self.assertEqual(len(commands),5);self.assertEqual([x[x.index("--journey")+1] for x in commands[1:]], ["obj-roundtrip","archive-cancellation","archive-edit-reload","acceptance"])
   self.assertEqual(sum("capacity" in x for x in commands),4)
   events=[json.loads(line) for line in (base/"cad-fresh-test-continuation.jsonl").read_text().splitlines()];self.assertEqual([x.get("journey") for x in events if x["event"]=="journey-end"],["obj-roundtrip","archive-cancellation","archive-edit-reload","acceptance"])

 def test_archive_reload_driver_uses_exact_private_journey(self):
  spec=importlib.util.spec_from_file_location("private_driver",ROOT/"run-cad-obj-roundtrip.py");driver=importlib.util.module_from_spec(spec);spec.loader.exec_module(driver)
  self.assertEqual(driver.journey_contract("archive-edit-reload",True),("cad-archive-edit-reload-journey","an edited archive restores its exact document after page reload"))
  with self.assertRaises(ValueError):driver.journey_contract("archive-edit-reload",False)

 def test_archive_reload_deadline_funds_both_languages(self):
  spec=importlib.util.spec_from_file_location("private_driver_deadline",ROOT/"run-cad-obj-roundtrip.py");driver=importlib.util.module_from_spec(spec);spec.loader.exec_module(driver)
  rows=json.loads((ROOT/"cad-browser-deadline-cases.json").read_text())
  with sqlite3.connect(":memory:") as db:
   for row in rows:
    expected,=db.execute("SELECT ? * COALESCE((SELECT SUM(value) FROM json_each(?)),0) + ?",(row["languages"],json.dumps(row["perLanguageSeconds"]),row["overheadSeconds"])).fetchone()
    self.assertEqual(expected,row["expectedSeconds"]);self.assertEqual(driver.browser_deadline(row["name"]),expected)

 def test_shared_continuation_deadline_never_exceeds_parent(self):
  self.assertLess(subject.CONTINUATION_SECONDS,30000)
  self.assertEqual(subject.child_budget(1000,0),1000)
  self.assertEqual(subject.child_budget(10000,0),subject.LIMIT_SECONDS)
  with self.assertRaises(TimeoutError):subject.child_budget(1000,1000)

if __name__=="__main__":unittest.main()

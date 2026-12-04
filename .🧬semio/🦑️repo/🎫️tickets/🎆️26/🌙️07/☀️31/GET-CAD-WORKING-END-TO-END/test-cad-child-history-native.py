"""🧪 Exact named CAD History verdict and source-binding laws."""
import hashlib,importlib.util,json,sqlite3,sys,tempfile,tomllib,unittest
from types import SimpleNamespace
from unittest.mock import patch
from pathlib import Path
HERE=Path(__file__).resolve().parent;sys.dont_write_bytecode=True;sys.path.insert(0,str(HERE))
spec=importlib.util.spec_from_file_location("history",HERE/"run-cad-child-history-owned.py");history=importlib.util.module_from_spec(spec);spec.loader.exec_module(history)
obj_spec=importlib.util.spec_from_file_location("obj_watch",HERE/"watch-cad-obj-test-file.py");obj_watch=importlib.util.module_from_spec(obj_spec);obj_spec.loader.exec_module(obj_watch)
class Laws(unittest.TestCase):
 def test_verdict_vectors(self):
  rows=json.loads((HERE/"cad-child-history-native-vectors.json").read_text())
  with sqlite3.connect(":memory:") as db:
   for row in rows:
    expected,=db.execute("select ?=0 and json_array_length(?)=1 and json_extract(?,?)=? and json_extract(?,?)=? and ? like ?",(row["exit"],json.dumps(row["verdicts"]),json.dumps(row["verdicts"]),"$[0][0]",history.LAW,json.dumps(row["verdicts"]),"$[0][1]","ok",row["summary"],"test result: ok. 1 passed; 0 failed; 0 ignored%")).fetchone()
    self.assertEqual(bool(expected),row["accepted"],row["id"])
    text="\n".join([*[f"test {name} ... {result}" for name,result in row["verdicts"]],row["summary"]])+"\n"
    self.assertEqual(history.named_verdict(text,row["exit"]),row["accepted"],row["id"])
 def test_interleaved_heartbeat_and_conflicts(self):
  line=f"test {history.LAW} ... [repo] still working after 60 s; last phase started: source.inventory.imports\nok\ntest result: ok. 1 passed; 0 failed; 0 ignored;\n"
  self.assertTrue(history.named_verdict(line,0));self.assertFalse(history.named_verdict(line+"test unrelated ... FAILED\n",0));self.assertFalse(history.named_verdict(line+"test result: ok. 1 passed; 0 failed; 0 ignored;\n",0))
 def test_snapshot_binding(self):
  snapshot="sha256:0123456789ab";line=f"Result is bound to source snapshot {snapshot} (root).\n"
  self.assertTrue(history.source_binding(line,snapshot));self.assertFalse(history.source_binding(line+line,snapshot));self.assertFalse(history.source_binding(line,"sha256:abcdef012345"));self.assertFalse(history.source_binding("",snapshot))
 def test_terminal_check_refuses_a_rewritten_scoped_file_or_reused_lane(self):
  with tempfile.TemporaryDirectory(dir=history.OUT) as folder:
   lane=Path(folder)/"lane";lane.mkdir()
   source=lane/"source.rs";source.write_bytes(b"before")
   receipt=lane.with_name("lane.receipt.json");receipt.write_bytes(b"initial")
   witness={"sourceRoot":str(lane),"snapshotReceiptSha256":hashlib.sha256(b"initial").hexdigest(),"trackedSources":{"source.rs":hashlib.sha256(b"before").hexdigest()}}
   self.assertTrue(history.held_sources_unchanged(witness))
   source.write_bytes(b"after")
   self.assertFalse(history.held_sources_unchanged(witness))
   source.write_bytes(b"before")
   receipt.write_bytes(b"reused")
   self.assertFalse(history.held_sources_unchanged(witness))
   receipt.unlink()
   self.assertFalse(history.held_sources_unchanged(witness))
   self.assertFalse(history.held_sources_unchanged(None))
 def test_cleanup_terminates_and_reaps_group_on_interruption(self):
  calls=[];child=SimpleNamespace(pid=73,poll=lambda:None,wait=lambda **kwargs:calls.append(("wait",kwargs)))
  history.cleanup_child(child,platform="posix",send_group=lambda pid,sig:calls.append((pid,sig)))
  self.assertEqual(calls,[(73,history.signal.SIGTERM),("wait",{"timeout":30})])
 def test_cleanup_escalates_to_group_kill(self):
  calls=[]
  def wait(**kwargs):
   calls.append(("wait",kwargs))
   if kwargs:raise history.subprocess.TimeoutExpired("cargo",30)
  child=SimpleNamespace(pid=73,poll=lambda:None,wait=wait)
  history.cleanup_child(child,platform="posix",send_group=lambda pid,sig:calls.append((pid,sig)))
  self.assertEqual(calls,[(73,history.signal.SIGTERM),("wait",{"timeout":30}),(73,history.signal.SIGKILL),("wait",{})])
 def test_main_wraps_observation_in_finally(self):
  source=(HERE/"run-cad-child-history-owned.py").read_text();self.assertIn("finally:cleanup_child(child)",source);self.assertIn("signal.signal(signal.SIGTERM,terminate)",source)
 def test_retained_store_exact_two_vectors(self):
  rows=json.loads((HERE/"cad-retained-store-native-vectors.json").read_text());laws=history.STORE_LAWS
  with sqlite3.connect(":memory:") as db:
   for row in rows:
    encoded=json.dumps(row["verdicts"]);expected,=db.execute("select ?=0 and json_array_length(?)=2 and (select count(distinct json_extract(value,?)) from json_each(?))=2 and (select count(*) from json_each(?) where json_extract(value,?) in (?,?) and json_extract(value,?)=?)=2",(row["exit"],encoded,"$[0]",encoded,encoded,"$[0]",*laws,"$[1]","ok")).fetchone()
    self.assertEqual(bool(expected),row["accepted"],row["id"])
    text="\n".join([*[f"test {name} ... {result}" for name,result in row["verdicts"]],"test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;"])+"\n"
    self.assertEqual(history.named_verdict(text,row["exit"],laws),row["accepted"],row["id"])
  self.assertFalse(history.named_verdict("test result: ok. 2 passed; 0 failed; 0 ignored;\n",0,laws))
 def test_scope_default_and_exact_commands(self):
  cad=history.scope_config("cad");store=history.scope_config("retained-store")
  self.assertEqual(cad["laws"],(history.LAW,));self.assertEqual(store["laws"],history.STORE_LAWS)
  self.assertEqual(history.parse_arguments(["--label","test","--wait-pid","42"]).scope,"cad")
  self.assertEqual(history.parse_arguments(["--scope","retained-store","--label","test","--wait-pid","42"]).scope,"retained-store")
  catalog=history.scope_config("trusted-catalog")
  self.assertEqual(history.parse_arguments(["--scope","trusted-catalog","--label","test","--wait-pid","42"]).scope,"trusted-catalog")
  catalog_command=history.cargo_command(catalog)
  self.assertIn("--lib",catalog_command);self.assertNotIn("--test",catalog_command)
  unit=(history.ROOT/history.CATALOG_TESTS).read_text()
  for law in catalog["laws"]:
   self.assertIn("async fn "+law.removeprefix("unit::")+"(",unit)
  text="\n".join([*(f"test {law} ... ok" for law in catalog["laws"]),"test result: ok. 3 passed; 0 failed; 0 ignored;"])
  self.assertTrue(history.named_verdict(text,0,catalog["laws"]))
  self.assertFalse(history.named_verdict(text.replace(catalog["laws"][0],"unit::unrelated"),0,catalog["laws"]))
  mesh_obj=history.scope_config("mesh-obj");mesh_brep=history.scope_config("mesh-brep");mesh_sew=history.scope_config("mesh-sew")
  for scope,config in (("mesh-obj",mesh_obj),("mesh-brep",mesh_brep),("mesh-sew",mesh_sew)):
   self.assertEqual(history.parse_arguments(["--scope",scope,"--label","test","--wait-pid","42"]).scope,scope)
   if scope=="mesh-obj":self.assertIn("obj_codec",history.cargo_command(config))
   else:self.assertIn("--lib",history.cargo_command(config))
   declarations="\n".join((history.ROOT/p).read_text() for p in config["tracked"] if p.suffix==".rs")
   for law in config["laws"]:
    self.assertIn("fn "+law.rsplit("::",1)[-1]+"(",declarations)
   expected="\n".join([*(f"test {law} ... ok" for law in config["laws"]),f"test result: ok. {len(config['laws'])} passed; 0 failed; 0 ignored;"])
   self.assertTrue(history.named_verdict(expected,0,config["laws"]))
   self.assertFalse(history.named_verdict(expected.replace(config["laws"][0],"unrelated::test"),0,config["laws"]))
  panes=history.scope_config("cad-pane-address")
  self.assertEqual(history.parse_arguments(["--scope","cad-pane-address","--label","test","--wait-pid","42"]).scope,"cad-pane-address")
  pane_suite=next(row for row in tomllib.loads((history.ROOT/panes["manifest"]).read_text())["test"] if row["name"]=="cad_editor_view_model")
  self.assertIn(panes["test"],history.cargo_command(panes))
  self.assertIn((history.ROOT/panes["manifest"]).parent.joinpath(pane_suite["path"]).resolve().relative_to(history.ROOT),panes["tracked"])
  laws=("view_model::pane_addressed_by_open_window_instance_id_resolves","view_model::pane_addressed_window_commands_reject_a_foreign_or_unknown_pane")
  self.assertEqual(panes["laws"],laws)
  declarations="\n".join((history.ROOT/p).read_text() for p in panes["tracked"] if p.suffix==".rs")
  for law in laws:self.assertIn("fn "+law.rsplit("::",1)[1]+"(",declarations)
  for exit_code,verdicts in ((0,laws),(0,laws[:1]),(0,(laws[0],"view_model::unrelated")),(137,laws)):
   with sqlite3.connect(":memory:") as db:
    expected,=db.execute("select ?=0 and (select count(distinct value) from json_each(?) where value in (?,?))=2",(exit_code,json.dumps(verdicts),*laws)).fetchone()
   text="\n".join([*(f"test {law} ... ok" for law in verdicts),f"test result: ok. {len(verdicts)} passed; 0 failed; 0 ignored;"])
   self.assertEqual(history.named_verdict(text,exit_code,panes["laws"]),bool(expected))
  paid_read=history.scope_config("paid-cad-read")
  self.assertEqual(history.parse_arguments(["--scope","paid-cad-read","--label","test","--wait-pid","42"]).scope,"paid-cad-read")
  self.assertIn("cad_editor_commands_lanes",history.cargo_command(paid_read))
  paid_test=(history.ROOT/history.PAID_CAD_TEST).read_text()
  self.assertIn("fn "+history.PAID_CAD_LAW.rsplit("::",1)[1]+"(",paid_test)
  text=f"test {history.PAID_CAD_LAW} ... ok\ntest result: ok. 1 passed; 0 failed; 0 ignored;"
  self.assertTrue(history.named_verdict(text,0,paid_read["laws"]))
  self.assertFalse(history.named_verdict(text.replace("command_fixtures_and_retained_lanes::",""),0,paid_read["laws"]))
  stdio=history.scope_config("stdio-registration")
  self.assertEqual(history.parse_arguments(["--scope","stdio-registration","--label","test","--wait-pid","42"]).scope,"stdio-registration")
  self.assertIn("registered_surfaces",history.cargo_command(stdio))
  manifest=history.ROOT/history.STDIO_CAD/"📦️packages/🦀️rust/Cargo.toml"
  preparation=tomllib.loads(manifest.read_text())["package"]["metadata"]["semio"]["preparation"]
  self.assertEqual(preparation["command"],["composition","prepare-owner","stdio-cad"])
  self.assertEqual((manifest.parent/preparation["script"]).resolve(),history.ROOT/history.STDIO/"📦️packages/🦀️rust/🛠️prepare/📜️script.ts")
  self.assertIn(history.STDIO/"🧩️composition/🔣️.json",stdio["tracked"])
  self.assertIn(history.STDIO/"📦️packages/🦀️rust/🛠️prepare/📜️script.ts",stdio["tracked"])
  for group in ("✏️editors","👁️viewers"):
   registration=history.STDIO_CAD/"🧩️apps"/group/"🪪️registration"
   self.assertIn(registration/"🦀️.rs",stdio["tracked"])
   self.assertIn(registration/"📦️packages/🦀️rust/Cargo.toml",stdio["tracked"])
  registration=(history.ROOT/history.STDIO_REGISTRATION).read_text()
  for law in stdio["laws"]:
   self.assertIn("fn "+law+"(",registration)
  for config in (cad,store,catalog,mesh_obj,mesh_brep,mesh_sew,paid_read,stdio):
   command=history.cargo_command(config);self.assertEqual(command[-3-len(config["laws"]):-3],list(config["laws"]))
   self.assertEqual(command[-3:], ["--exact","--test-threads=1","--nocapture"])
   self.assertTrue(all((history.ROOT/p).is_file() for p in config["tracked"]))
 def test_native_proof_requires_an_issued_fresh_snapshot(self):
  environment=history.cargo_environment({"SEMIO_SOURCE_SNAPSHOT_MODE":"off","SEMIO_SOURCE_SNAPSHOT_FRESH":"0"})
  self.assertEqual(environment["SEMIO_SOURCE_SNAPSHOT_MODE"],"on")
  self.assertEqual(environment["SEMIO_SOURCE_SNAPSHOT_FRESH"],"1")
  self.assertEqual(environment["SEMIO_TICKET_DIR"],str(history.TICKET))
  for field in ("SEMIO_SOURCE_SNAPSHOT","SEMIO_SCRIPT_PROCESS_INVOCATION"):
   with self.assertRaises(ValueError):history.cargo_environment({field:"inherited"})
 def test_standard_obj_waits_for_the_physical_compiler_backing_before_capture(self):
  backing=Path("/physical-native-backing")
  probe={"native_storage_backing":lambda:backing,"native_storage_deficit":lambda path:next(deficits) if path==backing else 100}
  for gaps,times,expected in (((120,0),(0,5),True),((120,),(0,10),False)):
   deficits=iter(gaps);messages=[]
   with sqlite3.connect(":memory:") as db:
    verdict,=db.execute("select exists(select 1 from json_each(?) where value=0)",(json.dumps(gaps),)).fetchone()
   with patch.object(obj_watch.runpy,"run_path",return_value=probe),patch.object(obj_watch.time,"monotonic",side_effect=times),patch.object(obj_watch.time,"sleep") as pause:
    self.assertEqual(expected,bool(verdict))
    self.assertEqual(obj_watch.wait_native_backing(10,messages.append),expected)
    pause.assert_called_once_with(5)
   self.assertIn("physical-native-backing",messages[0])
 def test_standard_native_file_receipt(self):
  vectors=json.loads((HERE/"cad-standard-native-test-file-vectors.json").read_text())
  with sqlite3.connect(":memory:") as db:
   for vector in vectors:
    scope=vector["scope"]
    row={"file":obj_watch.target_for_scope(scope),"mode":"cargo","suite":"cargo-test","status":"passed","pass":vector["count"],"fail":0}
    if vector["remote"]:row["ranOn"]="g1-m04"
    terminal="Result is bound to source snapshot sha256:aaaaaaaaaaaa (root)." if vector["bound"] else ""
    oracle=bool(db.execute("select ? and not ? and ? >= case when ? = 'obj' then 3 else 1 end",(vector["bound"],vector["remote"],vector["count"],scope)).fetchone()[0])
    self.assertEqual(obj_watch.exact_result(scope,{"status":"passed","files":[row]},terminal),oracle,vector)
    self.assertEqual(oracle,vector["pass"],vector)

 def test_optional_native_storage_wait_uses_the_compiler_volume_watermark(self):
  base=["--scope","mesh-obj","--label","test","--wait-pid","42"]
  self.assertFalse(history.parse_arguments(base).wait_native_storage)
  self.assertTrue(history.parse_arguments([*base,"--wait-native-storage"]).wait_native_storage)
  floor=8*2**30
  storage=history.ROOT/".cache/b/r/m"
  backing=storage.parent
  query_result=SimpleNamespace(stdout=json.dumps(str(backing)))
  with patch.object(history.subprocess,"run",return_value=query_result) as query:
   self.assertEqual(history.native_storage_backing(),backing)
   self.assertIn("nativeImageShardPartitionOfV1",query.call_args.args[0][-1])
  for available in (floor-1,floor,floor+1):
   with sqlite3.connect(":memory:") as db:
    expected=db.execute("select max(0,?-?)",(floor,available)).fetchone()[0]
   with patch.object(history,"disk_usage",return_value=SimpleNamespace(free=available)) as sample:
    self.assertEqual(history.native_storage_deficit(backing),expected)
    sample.assert_called_once_with(backing)
 def test_stdio_requires_its_terminal_and_no_duplicate(self):
  exact={"jobId":history.STDIO_ORIGINAL_JOB,"key":history.STDIO_ORIGINAL_KEY,"exit":"failed"}
  earlier={"jobId":"earlier","key":history.STDIO_ORIGINAL_KEY,"exit":"ok"}
  other={"jobId":"other","key":history.STDIO_ORIGINAL_KEY.split("@",1)[0]+"@other"}
  self.assertTrue(history.exact_stdio_retirement({"finished":[exact]}))
  self.assertFalse(history.exact_stdio_retirement({"finished":[earlier]}))
  self.assertFalse(history.exact_stdio_retirement({"finished":[exact,exact]}))
  self.assertFalse(history.exact_stdio_retirement({"finished":[exact],"running":[exact]}))
  self.assertFalse(history.exact_stdio_retirement({"finished":[exact],"queued":[other]}))
 def test_stdio_retry_proves_exact_source_bound_terminal(self):
  config=history.scope_config("stdio-registration")
  snapshot="sha256:0123456789ab"
  receipt={"version":1,"scope":"stdio-registration","laws":list(config["laws"]),"passed":False,"exitCode":137,
           "sourceWitness":{"snapshot":snapshot},"command":history.cargo_command(config)}
  log=["Owner PID 42; awaiting [41]", "Exact stdio-registration-source-bound UNVERIFIED OR FAILED"]
  cargo=["repository:command was killed by SIGKILL", f"Result is bound to source snapshot {snapshot} (root)."]
  self.assertEqual(history.stdio_retry_owner(receipt,log,cargo),42)
  for change in ({"passed":True},{"exitCode":1},{"scope":"cad"},{"laws":[]},{"command":[]},{"sourceWitness":None}):
   self.assertIsNone(history.stdio_retry_owner({**receipt,**change},log,cargo))
  self.assertIsNone(history.stdio_retry_owner(receipt,log,cargo[:1]))
  self.assertIsNone(history.stdio_retry_owner(receipt,log,cargo[1:]))
  self.assertIsNone(history.stdio_retry_owner(receipt,log+["new owner"],cargo))
 def test_stdio_retry_uses_the_owned_terminal_after_losing_the_witness(self):
  config=history.scope_config("stdio-registration")
  receipt={"version":1,"scope":"stdio-registration","laws":list(config["laws"]),"passed":False,"exitCode":137,
           "sourceWitness":None,"command":history.cargo_command(config)}
  log=["Owner PID 42; awaiting [41]", "Exact stdio-registration-source-bound UNVERIFIED OR FAILED"]
  with sqlite3.connect(":memory:") as db:
   for row in json.loads((HERE/"stdio-lost-witness-retry-vectors.json").read_text()):
    captured=[f"Source snapshot sha256:{sha}: 10 files (0 copied, 0 removed, 1 rounds, 2.00 s). This run reads only the snapshot; edits do not affect it." for sha in row["captures"]]
    kill=["repository:command was killed by SIGKILL"] if row["killed"] else []
    cargo=[*captured,*kill,f"Result is bound to source snapshot sha256:{row['terminal']} (root)."]
    oracle=bool(db.execute("select json_array_length(?)=1 and json_extract(?, '$[0]')=? and ?",(json.dumps(row["captures"]),json.dumps(row["captures"]),row["terminal"],row["killed"])).fetchone()[0])
    self.assertEqual(oracle,row["accepted"])
    self.assertEqual(history.stdio_retry_owner(receipt,log,cargo),42 if oracle else None,row)

 def test_stdio_retry_proves_exact_precompile_storage_refusal(self):
  config=history.scope_config("stdio-registration")
  snapshot="sha256:0123456789ab"
  receipt={"version":1,"scope":"stdio-registration","laws":list(config["laws"]),"passed":False,
           "sourceWitness":None,"command":history.cargo_command(config)}
  log=["Owner PID 42; awaiting [41]", "Exact stdio-registration-source-bound UNVERIFIED OR FAILED"]
  captured=f"Source snapshot {snapshot}: 3 files (1 copied, 0 removed, 1 rounds, 1.00 s). This run reads only the snapshot; edits by others from now on do not touch it."
  volume=history.ROOT/".cache/b/r/m"
  refusal=f"The host volume {volume} has only 7.94 GiB free (critical below 8 GiB): no new lane or image growth is started until space is freed. Nothing was lost."
  with sqlite3.connect(":memory:") as db:
   for row in json.loads((HERE/"stdio-storage-retry-vectors.json").read_text()):
    oracle,=db.execute("select ?=1 and ?=1 and ?=1 and not ?",(row["exit"],row["refusals"],row["bindings"],row["compile"])).fetchone()
    self.assertEqual(bool(oracle),row["owner"])
    cargo=[captured,*[refusal]*row["refusals"],*(["Compiling semio-hub-stdio-cad"] if row["compile"] else []),
           "repository:command failed with exit code 1",*[f"Result is bound to source snapshot {snapshot} (root)."]*row["bindings"]]
    self.assertEqual(history.stdio_retry_owner({**receipt,"exitCode":row["exit"]},log,cargo),42 if oracle else None,row)
if __name__=="__main__":unittest.main()

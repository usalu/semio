"""🧪️ Verify the Flow pre-admission wait and exact source scope."""
import importlib.util
import json
from pathlib import Path
import sqlite3
import sys
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch
sys.dont_write_bytecode=True
HERE=Path(__file__).resolve().parent
spec=importlib.util.spec_from_file_location("flow_owner",HERE/"run-prepared-flow-laws.py");flow=importlib.util.module_from_spec(spec);spec.loader.exec_module(flow)

class FlowWait(unittest.TestCase):
 def test_wait_vectors(self):
  db=sqlite3.connect(":memory:")
  for row in json.loads((HERE/"flow-wait-pid-cases.json").read_text()):
   states=iter(row["states"]);current=[next(states)];ticks=[0]
   def alive(pid):return pid in current[0]
   def sleep(_):ticks[0]+=1;current[0]=next(states,current[0])
   actual=flow.wait_for_owners([17],1,alive=alive,now=lambda:ticks[0],sleep=sleep,notice=lambda _:None)
   expected=bool(db.execute("select ? = ?",(row["expected"],"ready")).fetchone()[0]);self.assertEqual(actual,expected,row["name"])
 def test_parser_refuses_bad_or_nested_wait(self):
  self.assertEqual(flow.parse_arguments(["trial"]).wait_pid,[])
  self.assertEqual(flow.parse_arguments(["trial","--wait-pid","17"]).wait_pid,[17])
  for argv in (["trial","--wait-pid","0"],["trial","--wait-pid","17","--admitted"],["trial","--wait-seconds","86401"]):
   with self.subTest(argv=argv),self.assertRaises(SystemExit):flow.parse_arguments(argv)
 def test_timeout_prevents_capacity_and_package_discovery(self):
  with tempfile.TemporaryDirectory(dir=HERE/"🗑️generated") as directory,patch.object(flow,"generated",Path(directory)),patch.object(flow.runpy,"run_path",return_value={"alive":lambda _:True}),patch.object(flow,"wait_for_owners",return_value=False),patch.object(flow.subprocess,"run") as run,patch.object(Path,"rglob",side_effect=AssertionError("discovery ran")):
   self.assertEqual(flow.main(["unit-test-only","--wait-pid","17","--wait-seconds","1"]),124);run.assert_not_called()
 def test_run_uses_standard_owned_cargo_and_requires_two_real_verdicts(self):
  with tempfile.TemporaryDirectory(dir=HERE/"🗑️generated") as directory:
   root=Path(directory);owner=root/"✏️s/🔌️plugins/🌊️flow";package=owner/"package";package.mkdir(parents=True)
   (owner/"Cargo.toml").write_text('[workspace]\nmembers=["package"]\n')
   (package/"Cargo.toml").write_text('[package]\nname="'+flow.name+'"\nworkspace=".."\n')
   cases=json.loads((HERE/"flow-native-owned-cases.json").read_text())
   with sqlite3.connect(":memory:") as oracle:
    for case in cases:
     def run(command,**options):
      self.assertEqual(command[:5],["repo","cargo","--store=shared","--configuration=prototype","--parallelism=1"])
      self.assertEqual(command[5:9],["--","test","--manifest-path",str(package/"Cargo.toml")])
      self.assertEqual(options["env"]["RUST_MIN_STACK"],"67108864")
      output=options["stdout"];print("Source snapshot sha256:bbbbbbbbbbbb: 12 files. This run reads only the snapshot.",file=output)
      for index,law in enumerate(command[command.index("--lib")+2:command.index("--exact")][:case["verdicts"]]):
       if index==0 and case.get("heartbeat"):
        print(f'test {law} ... {case["heartbeat"]}',file=output)
        print("ok",file=output)
       else:print(f"test {law} ... ok",file=output)
      print(f'test result: ok. {case["verdicts"]} passed; 0 failed; 0 ignored',file=output)
      print("Result is bound to source snapshot sha256:"+case["terminalSnapshot"]+" (root).",file=output)
      return SimpleNamespace(returncode=case["exit"])
     expected,=oracle.execute("select ?1=0 and ?2=2 and ?3='bbbbbbbbbbbb' and (?4 is null or ?4 glob '[[]repo] still working after * s; last phase started: source.inventory.imports')",(case["exit"],case["verdicts"],case["terminalSnapshot"],case.get("heartbeat"))).fetchone()
     self.assertEqual(bool(expected),case["accepted"])
     with patch.object(flow,"workspace",root),patch.object(flow,"generated",root),patch.object(flow,"source_paths",return_value=[]),patch.object(flow.subprocess,"run",side_effect=run):
      self.assertEqual(flow.main([case["label"]])==0,case["accepted"])
 def test_sources_include_both_actual_publication_owners(self):
  sources=[str(p) for p in flow.source_paths(Path.cwd(),Path("/tmp/owner"))];self.assertTrue(any("👶️child-operation-unit/🦀️.rs" in p for p in sources));self.assertTrue(any("🧩️composition/📬️publication/🦀️.rs" in p for p in sources));self.assertTrue(any("♻️frontier/🦀️.rs" in p for p in sources));self.assertTrue(any("✳️any/🧬️schema/🧬️mutations/🦀️.rs" in p for p in sources))

if __name__=="__main__":unittest.main()

"""🧪 Verify source-bound disk-refusal restart without launching Cargo."""
import importlib.util
import contextlib
import io
import os
import json
from pathlib import Path
import sqlite3
import tempfile
import sys
import unittest
from unittest.mock import patch
from types import SimpleNamespace

sys.dont_write_bytecode=True
HERE=Path(__file__).resolve().parent
sys.path.insert(0,str(HERE))
spec=importlib.util.spec_from_file_location("fresh",HERE/"run-cad-fresh-component.py")
fresh=importlib.util.module_from_spec(spec);spec.loader.exec_module(fresh)

class Restart(unittest.TestCase):
 def test_resource_only_fixture_matches_sqlite(self):
  rows=json.loads((HERE/"cad-resource-restart-vectors.json").read_text())
  with sqlite3.connect(":memory:") as db:
   for row in rows:
    variant=row["variant"];tracked={Path("a"):"a"*64,Path("b"):"b"*64};command=["repo","cargo","build"]
    lines=["Scoped CAD component build "+json.dumps(command),"Source at invocation "+"a"*64+" a","Source at invocation "+"b"*64+" b","Source snapshot sha256:aaaaaaaaaaaa: 3 files. This run reads only the snapshot", "Partition / has only 19.59 GiB free (91.4% used): this command needs 5.5 GiB (4 GiB for itself and 1.5 GiB cushion), after automatic collection. Largest consumers: x", "repo cargo exit 1"]
    driver="Warm CAD owner PID 91944; verified predecessor exit 137 and no live predecessor owner\n"
    owners={91944:False,91905:False}
    if variant in ("live","unknown"):owners[91944]=True
    if variant=="source":tracked[Path("a")]="c"*64
    if variant=="missing-exit":lines.pop()
    if variant=="duplicate-exit":lines.append("repo cargo exit 1")
    if variant=="success":lines[-1]="repo cargo exit 0"
    if variant=="artifact":lines.insert(-1,'{"reason":"compiler-artifact"}')
    if variant=="compiled":lines.insert(-1,"   Compiling some-crate v1")
    if variant=="warning":lines[-2]="Partition / low space warning"
    if variant=="two-snapshot":lines.insert(-1,lines[3])
    if variant=="command":command.append("--different")
    if variant=="driver":driver="unrelated owner\n"
    expected,=db.execute("select ? = 'valid'",(variant,)).fetchone();self.assertEqual(bool(expected),row["accepted"])
    try:out=fresh.resource_restart_evidence("\n".join(lines)+"\n",driver,command,tracked,lambda pid:owners[pid]);accepted=bool(out)
    except ValueError:accepted=False
    self.assertEqual(accepted,row["accepted"],row["id"])
 def test_unchanged_original_log_is_a_resource_refusal(self):
  previous=HERE/"🗑️generated/cad-fresh-after-warden-137.log";driver=HERE/"🗑️generated/cad-fresh-after-warden-137-driver.log"
  if not previous.exists() or not driver.exists():self.skipTest("prior evidence unavailable")
  witness=json.loads((HERE/"cad-resource-historical-witness.json").read_text());command=fresh.component_command();tracked={Path(path):digest for path,digest in witness["trackedSources"].items()}
  result=fresh.resource_restart_evidence(previous.read_text(),driver.read_text(),command,tracked,lambda _:False)
  with sqlite3.connect(":memory:") as db:
   matches,=db.execute("SELECT ? = ? AND ? = ?",(result["snapshot"],witness["snapshot"],result["oldLogSha256"],witness["logSha256"])).fetchone()
  self.assertTrue(matches)

 def test_no_launch_when_predecessor_changes_after_claim(self):
  with tempfile.TemporaryDirectory(dir=HERE/"🗑️generated") as folder:
   proof={"snapshot":"sha256:aaaaaaaaaaaa","oldLogSha256":"b"*64}
   with patch.object(fresh,"GENERATED",Path(folder)),patch.object(fresh.owner,"tracked_paths",return_value=(Path("a"),)),patch.object(fresh.owner,"digest",return_value="a"*64),patch.object(fresh,"verify_resource_restart",side_effect=[proof,ValueError("changed")]),patch.object(fresh.subprocess,"Popen") as launch,patch("sys.argv",["fresh","--label","new-cut","--resource-restart-from","after-warden-137"]):
    with self.assertRaises(ValueError):fresh.main()
    launch.assert_not_called()
   self.assertTrue((Path(folder)/"cad-fresh-after-warden-137-resource-restart-claim.json").exists())

 def test_valid_restart_emits_exact_owner_header_before_spawn(self):
  with tempfile.TemporaryDirectory(dir=HERE/"🗑️generated") as folder:
   proof={"snapshot":"sha256:aaaaaaaaaaaa","oldLogSha256":"b"*64};output=io.StringIO();seen=[]
   def launch(*_args,**_kwargs):
    seen.append(output.getvalue())
    return SimpleNamespace(poll=lambda:1,wait=lambda:1)
   with patch.object(fresh,"GENERATED",Path(folder)),patch.object(fresh.owner,"tracked_paths",return_value=(Path("a"),)),patch.object(fresh.owner,"digest",return_value="a"*64),patch.object(fresh,"verify_resource_restart",return_value=proof),patch.object(fresh.subprocess,"Popen",side_effect=launch),patch("sys.argv",["fresh","--label","new-cut","--resource-restart-from","after-warden-137"]),contextlib.redirect_stdout(output):
    self.assertEqual(fresh.main(),1)
   self.assertEqual(seen,[f"Warm CAD owner PID {os.getpid()}; verified resource predecessor after-warden-137\n"])

 def test_normal_owner_header_is_bound_before_spawn(self):
  with tempfile.TemporaryDirectory(dir=HERE/"🗑️generated") as folder:
   output=io.StringIO();seen=[]
   def launch(*_args,**_kwargs):seen.append(output.getvalue());raise RuntimeError("stop before launch")
   with patch.object(fresh,"GENERATED",Path(folder)),patch.object(fresh.owner,"tracked_paths",return_value=(Path("a"),)),patch.object(fresh.owner,"digest",return_value="a"*64),patch.object(fresh.subprocess,"Popen",side_effect=launch),patch("sys.argv",["fresh","--label","normal-test"]),contextlib.redirect_stdout(output):
    with self.assertRaisesRegex(RuntimeError,"stop before launch"):fresh.main()
   self.assertEqual(seen,[f"CAD fresh owner PID {os.getpid()}; label normal-test\n"])

if __name__=="__main__":unittest.main()

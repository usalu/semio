"""🧪 Exercise held Viewer dispatch and evidence without Cargo."""
import importlib.util
import json
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch

TICKET = Path(__file__).resolve().parent
sys.path.insert(0, str(TICKET))
spec = importlib.util.spec_from_file_location("viewer_runner", TICKET / "run-retained-copy-native.py")
runner = importlib.util.module_from_spec(spec)
spec.loader.exec_module(runner)

class HeldViewerTest(unittest.TestCase):
 def test_command_and_receipt(self):
  with tempfile.TemporaryDirectory(dir=TICKET / "🗑️generated") as folder:
   root=Path(folder); work=root / "run";work.mkdir()
   source={"digest":"sha256:"+"a"*64,"snapshotRoot":"/held/source","holderPid":42}
   (root / "acceptance-source-v11.json").write_text(json.dumps(source))
   def launch(command,cwd,env,stdout,stderr):
    self.assertEqual(command[:3],["repo","capacity","run"])
    self.assertIn("run-held-viewer-snapshot.ts", " ".join(command))
    self.assertIn("--manifest-path",command)
    self.assertTrue(command[command.index("--manifest-path")+1].startswith("/held/source/"))
    (work / "held-source.json").write_text(json.dumps({"version":1,"digest":source["digest"],"sourceRoot":source["snapshotRoot"],"holderPid":42,"runRoot":"/independent/root","verdict":"valid","exit":0}))
    return type("Result",(),{"returncode":0})()
   with patch.object(runner,"GENERATED",root),patch.object(runner.subprocess,"run",side_effect=launch):
    result=runner.run_native(runner.LANES[0],work,{},"v11")
   self.assertTrue(result["heldSourceValid"])
   self.assertEqual(result["exit"],0)

 def test_missing_proof_fails(self):
  with tempfile.TemporaryDirectory(dir=TICKET / "🗑️generated") as folder:
   root=Path(folder); work=root / "run";work.mkdir()
   (root / "acceptance-source-v11.json").write_text(json.dumps({"digest":"sha256:"+"a"*64,"snapshotRoot":"/held/source","holderPid":42}))
   with patch.object(runner,"GENERATED",root),patch.object(runner.subprocess,"run",return_value=type("Result",(),{"returncode":0})()):
    result=runner.run_native(runner.LANES[0],work,{},"v11")
   self.assertFalse(result["heldSourceValid"])
   self.assertEqual(result["exit"],1)

if __name__ == "__main__": unittest.main()

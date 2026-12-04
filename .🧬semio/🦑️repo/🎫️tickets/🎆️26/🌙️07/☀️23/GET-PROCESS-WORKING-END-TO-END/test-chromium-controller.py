"""🧪 Exercise Chromium acceptance custody without starting a browser."""
import ast
import contextlib
import io
import importlib.util
import json
from pathlib import Path
import tempfile
from unittest.mock import Mock, patch
import unittest

TICKET = Path(__file__).parent
SPEC = importlib.util.spec_from_file_location("chromium_controller", TICKET / "run-chromium-acceptance.py")
C = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(C)

class ControllerTest(unittest.TestCase):
 def test_prerequisites_and_separate_terminal_outcomes(self):
  with tempfile.TemporaryDirectory(dir=TICKET / "🗑️generated") as folder:
   root=Path(folder);tag="candidate";viewer="viewer"
   self.assertIsNone(C.publication(root,tag))
   upstream=root/f"{tag}-controller.status"
   upstream.write_text("source status=1")
   with self.assertRaisesRegex(ValueError,"source status=1"): C.publication(root,tag)
   upstream.unlink()
   (root/f"{tag}.status").write_text("published status=0")
   with self.assertRaises(ValueError): C.publication(root,tag)
   for name in ("process","robotic"): (root/f"{tag}-{name}-identity.value").write_text("a"*64+" "+"b"*64)
   self.assertEqual(len(C.publication(root,tag)),2)
   self.assertIsNone(C.terminals(root,tag,viewer))
   (root/f"{tag}-controller.status").write_text("light status=1")
   (root/f"{viewer}-controller.status").write_text("complete status=0")
   self.assertEqual(C.terminals(root,tag,viewer),{"grouped":"light status=1","viewer":"complete status=0"})
   (root/f"{tag}.status").write_text("build status=1")
   with self.assertRaises(ValueError): C.publication(root,tag)
 def test_recovered_group_is_independent_from_published_candidate(self):
  with tempfile.TemporaryDirectory(dir=TICKET / "🗑️generated") as folder:
   root=Path(folder)
   args=C.controller_arguments(["published", "viewer", "source", "chromium", "--group", "retained-firefox"])
   self.assertEqual(args.candidate,"published")
   self.assertEqual(args.group,"retained-firefox")
   (root/"published-controller.status").write_text("grouped-firefox status=1")
   (root/"viewer-controller.status").write_text("complete status=0")
   self.assertIsNone(C.terminals(root,args.group,args.viewer))
   (root/"retained-firefox-controller.status").write_text("complete status=0")
   self.assertEqual(C.terminals(root,args.group,args.viewer),{"grouped":"complete status=0","viewer":"complete status=0"})
   self.assertEqual(C.controller_arguments(["published", "viewer", "source", "chromium"]).group,"published")
 def test_probe_rejects_untrusted_wrong_order_or_errors(self):
  before=["a","b","c","d"];valid={"before":before,"after":["b","c","a","d"],"events":[{"type":"drop","trusted":True}],"errors":[],"preloadSha256":"a"*64}
  self.assertTrue(C.valid_probe(valid,"a"*64))
  for field,value in (("after",before),("events",[{"type":"drop","trusted":False}]),("errors",["oops"])):
   row=valid|{field:value};self.assertFalse(C.valid_probe(row,"a"*64))

 def test_managed_timeout_and_cleanup(self):
  child=Mock();child.communicate.return_value=("passed\n", "");child.returncode=0
  with patch.object(C.subprocess,"Popen",return_value=child):
   self.assertEqual(C.invoke_managed(["repo"],{},10800),"passed")
   child.communicate.assert_called_once_with(timeout=10800)
  for error in (C.subprocess.TimeoutExpired("repo",1), KeyboardInterrupt()):
   child=Mock();child.communicate.side_effect=error;child.poll.return_value=None
   with patch.object(C.subprocess,"Popen",return_value=child):
    with self.assertRaises(type(error)):C.invoke_managed(["repo"],{},1)
   child.terminate.assert_called_once();child.wait.assert_called_once_with(timeout=45)
 def test_rejects_nonpositive_managed_budget_before_work(self):
  for value in ("0","-1"):
   with patch.object(C.sys,"argv",["controller","candidate","viewer","source","tag","--managed-seconds",value]),contextlib.redirect_stderr(io.StringIO()):
    with self.assertRaises(SystemExit) as result:C.main()
   self.assertEqual(result.exception.code,2)
 def test_managed_cleanup_escalates(self):
  child=Mock();child.communicate.side_effect=C.subprocess.TimeoutExpired("repo",1);child.poll.return_value=None
  child.wait.side_effect=[C.subprocess.TimeoutExpired("repo",45),0]
  with patch.object(C.subprocess,"Popen",return_value=child):
   with self.assertRaises(C.subprocess.TimeoutExpired):C.invoke_managed(["repo"],{},1)
  child.terminate.assert_called_once();child.kill.assert_called_once();self.assertEqual(child.wait.call_count,2)
 def test_managed_phase_budget_wiring(self):
  tree=ast.parse((TICKET/"run-chromium-acceptance.py").read_text())
  calls=[n for n in ast.walk(tree) if isinstance(n,ast.Call)]
  option=next(n for n in calls if any(isinstance(a,ast.Constant) and a.value=="--managed-seconds" for a in n.args))
  self.assertEqual(next(k.value.value for k in option.keywords if k.arg=="default"),10800)
  for name in ("ready","invoke_managed"):
   call=next(n for n in calls if isinstance(n.func,ast.Name) and n.func.id==name)
   self.assertTrue(any(isinstance(a,ast.Attribute) and a.attr=="managed_seconds" for a in call.args))
  invoke=next(n for n in tree.body if isinstance(n,ast.FunctionDef) and n.name=="invoke")
  self.assertTrue(any(isinstance(n,ast.keyword) and n.arg=="timeout" and isinstance(n.value,ast.Constant) and n.value.value==600 for n in ast.walk(invoke)))

if __name__ == "__main__": unittest.main()

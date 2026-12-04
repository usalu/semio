"""🧪 Verify same-server CAD bytes are rechecked after successful browser execution."""
import contextlib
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
spec=importlib.util.spec_from_file_location("smoke",HERE/"smoke-canonical-cad.py")
smoke=importlib.util.module_from_spec(spec);spec.loader.exec_module(smoke)

class Custody(unittest.TestCase):
 def test_post_browser_fail_closed(self):
  cases=json.loads((HERE/"cad-post-browser-custody-vectors.json").read_text())
  with sqlite3.connect(":memory:") as oracle:
   for case in cases:
    with self.subTest(case=case["name"]),tempfile.TemporaryDirectory(dir=smoke.GENERATED) as folder:
     output=Path(folder);reference=output/"reference.json";reference.write_text("original")
     calls=[];browser=[];counts={"verify":0,"descriptors":0};server={"live":True}
     def start(*_args,**opts):
      opts["stdout"].write("serving cad for agent\n");opts["stdout"].flush()
      return SimpleNamespace(poll=lambda:None if server["live"] else 1)
     def run(command,**_opts):
      calls.append(command)
      if any(str(value).endswith("verify-served-cad.ts") for value in command):
       counts["verify"]+=1
       return SimpleNamespace(returncode=case["postCore"] if counts["verify"]==2 else 0,stdout="")
      if any(str(value).endswith("check-staged-descriptors.py") for value in command):
       counts["descriptors"]+=1
       content="changed" if counts["descriptors"]==2 and case["postDescriptors"]=="changed" else "identical"
       return SimpleNamespace(returncode=0,stdout=content)
      raise AssertionError(command)
     def journey(*_args):
      browser.append(True)
      if case["server"]=="dead":server["live"]=False
      if case["reference"]=="changed":reference.write_text("changed")
      return case["browser"]
     args=["smoke","--managed-reference",str(reference)]
     with patch.object(smoke,"GENERATED",output),patch("sys.argv",args),patch.object(smoke.subprocess,"Popen",side_effect=start),patch.object(smoke.subprocess,"run",side_effect=run),patch.object(smoke,"stop"),patch.object(smoke,"verify_browser",side_effect=journey),patch.object(smoke.urllib.request,"urlopen") as http:
      http.return_value.__enter__.return_value.status=200
      actual=smoke.main()
     expected,=oracle.execute("select case when ? != 0 then ? when ? != 'same' or ? = 'dead' then 2 when ? != 0 then ? when ? != 'same' then 2 else 0 end",(case["browser"],case["browser"],case["reference"],case["server"],case["postCore"],case["postCore"],case["postDescriptors"])).fetchone()
     self.assertEqual(expected,case["exit"]);self.assertEqual(actual,expected)
     self.assertEqual(counts["verify"],case["verifications"]);self.assertEqual(len(browser),1)

 def test_transpiled_reference_binds_names_and_bytes(self):
  with tempfile.TemporaryDirectory(dir=smoke.GENERATED) as folder:
   root=Path(folder);core=root/"semio_hub_cad_component.core.wasm";core.write_bytes(b"first")
   original=smoke.reference_custody(["a"*64,str(root)])
   core.write_bytes(b"second");self.assertNotEqual(smoke.reference_custody(["a"*64,str(root)]),original)
   core.write_bytes(b"first");(root/"semio_hub_cad_component.core2.wasm").write_bytes(b"other")
   self.assertNotEqual(smoke.reference_custody(["a"*64,str(root)]),original)

if __name__=="__main__":unittest.main()

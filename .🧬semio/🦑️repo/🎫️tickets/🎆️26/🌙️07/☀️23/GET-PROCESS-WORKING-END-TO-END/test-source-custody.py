#!/usr/bin/env python3
"""🧪 Exercise grouped source custody without starting browser processes."""
import json
import os
import signal
import time
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

T = Path(__file__).resolve().parent
HELPER = T / "grouped-source-custody.py"
G = T / "🗑️generated"

class CustodyTest(unittest.TestCase):
 def test_contract_and_terminal_vectors(self):
  G.mkdir(exist_ok=True)
  with tempfile.TemporaryDirectory(dir=G) as d:
   root=Path(d); contract=root/"candidate-source-consumers.json"; pin=root/"pin"; report=root/"report.json"
   def run(*args): return subprocess.run([sys.executable, str(HELPER), *map(str,args)], capture_output=True, text=True, timeout=5)
   def prepare(values, group="candidate-browser"):
    contract.write_text(json.dumps(values)); return run("pin",contract,pin,"candidate",group)
   for values in (["a","b"], ["a","a","c"], ["../a","b","c"], ["a","b",3]):
    self.assertNotEqual(prepare(values).returncode,0)
   self.assertNotEqual(prepare(["a","b","c"],"other-browser").returncode,0)
   self.assertEqual(prepare(["a","b","c"]).returncode,0)
   for tag, status in (("a","complete status=0\n"),("b","failed status=1\n"),("c","complete status=0")):
    (root/f"{tag}-controller.status").write_text(status)
   self.assertNotEqual(run("wait",contract,pin,root,report,"0.1").returncode,0)
   self.assertEqual(json.loads(report.read_text())["status"],"timeout")
   (root/"c-controller.status").write_text("failed status=1\n")
   self.assertEqual(run("wait",contract,pin,root,report,"0.1").returncode,0)
   settled=json.loads(report.read_text())
   self.assertEqual(settled["status"],"complete")
   self.assertEqual(settled["terminalReceipts"],{"a":"complete status=0","b":"failed status=1","c":"failed status=1"})
   self.assertIs(settled["consumersPassed"],False)
   (root/"b-controller.status").write_text("complete status=0\n")
   (root/"c-controller.status").write_bytes(b"complete status=0\r\n")
   self.assertEqual(run("wait",contract,pin,root,report,"0.1").returncode,0)
   self.assertIs(json.loads(report.read_text())["consumersPassed"],True)
   contract.write_text('["a", "b", "c"] ')
   self.assertNotEqual(run("wait",contract,pin,root,report,"0.1").returncode,0)
   self.assertEqual(json.loads(report.read_text())["status"],"contract-changed")

 def test_exit_handoff_and_signal(self):
  source=(T/"run-grouped-browser-acceptance.sh").read_text()
  finish=source[source.index("finish() {"):source.index("trap finish EXIT")]
  G.mkdir(exist_ok=True)
  with tempfile.TemporaryDirectory(dir=G) as d:
   root=Path(d); contract=root/"contract"; pin=root/"pin"; report=root/"group-source-custody.json"
   contract.write_text('["a","b","c"]'); pin.write_bytes(contract.read_bytes())
   env=dict(os.environ,T=str(T),G=str(root),V="group",custody_contract=str(contract),custody_pin=str(pin),custody_report=str(report))
   script=finish+"\nrunner= preview= terminal_file= custody=1 custody_pid= custody_cancel=0 phase=failed\ntrap finish EXIT\nexit 1\n"
   process=subprocess.Popen(["zsh","-c",script],env=env,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
   deadline=time.monotonic()+3
   while not (root/"group-group.status").exists() and time.monotonic()<deadline: time.sleep(.01)
   self.assertEqual((root/"group-group.status").read_text(),"failed status=1\n")
   os.kill(process.pid, signal.SIGTERM)
   process.communicate(timeout=8)
   self.assertNotEqual(process.returncode,0)
   self.assertEqual(json.loads(report.read_text())["status"],"cancelled")

 def test_admission_precedes_full_preflight(self):
  source=(T/"run-grouped-browser-acceptance.sh").read_text()
  self.assertLess(source.index('custody_contract="$G/$PROCESS_ACCEPTANCE_IDENTITY_TAG-source-consumers.json"'),source.index('scenario_files=$(python3'))
  admission=source[source.index('custody_contract="$G/$PROCESS_ACCEPTANCE_IDENTITY_TAG-source-consumers.json"'):source.index('scenario_files=$(python3')]
  self.assertIn('phase=source-custody', admission)
  self.assertIn('"$custody_report" 86400 &',source)

 def test_group_receipt_failure_does_not_wait(self):
  source=(T/"run-grouped-browser-acceptance.sh").read_text()
  finish=source[source.index("finish() {"):source.index("trap finish EXIT")]
  G.mkdir(exist_ok=True)
  with tempfile.TemporaryDirectory(dir=G) as d:
   root=Path(d); contract=root/"contract"; pin=root/"pin"; report=root/"group-source-custody.json"
   contract.write_text('["a","b","c"]'); pin.write_bytes(contract.read_bytes())
   env=dict(os.environ,T=str(T),G=str(root),V="group",custody_contract=str(contract),custody_pin=str(pin),custody_report=str(report))
   script='mv() { if [[ $3 == *-group.status ]]; then return 1; fi; command mv "$@"; }\n'+finish+"\nrunner= preview= terminal_file= custody=1 custody_pid= custody_cancel=0 phase=complete\ntrap finish EXIT\nexit 0\n"
   result=subprocess.run(["zsh","-c",script],env=env,capture_output=True,timeout=3)
   self.assertNotEqual(result.returncode,0)
   self.assertEqual(json.loads(report.read_text())["status"],"group-receipt-failed")

if __name__ == "__main__": unittest.main()

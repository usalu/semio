"""🧪 Exercise grouped grant handoff and custody modes without browser execution."""
import json
from pathlib import Path
import subprocess
import tempfile
import unittest

T = Path(__file__).parent
SCRIPT = T / "run-grouped-browser-acceptance.sh"
ACTIVATION = T / "activate-published-process.ts"
CASES = json.loads((T / "grouped-phase-cases.json").read_text())

class GroupedPhaseTest(unittest.TestCase):
 def test_transition_vectors(self):
  source = SCRIPT.read_text()
  tail = source[source.index("phase=light\nlight_result=0"):]
  for case in CASES:
   with self.subTest(case=case["name"]):
    prefix = """run_grant() { print -r -- grant:$1; if [[ $1 == light ]]; then return $LIGHT; else return $HEAVY; fi; }
check_local_publications() { print local; return $LOCAL; }
check_publications() { print served; return $SERVED; }
"""
    env = {"LIGHT":str(case["light"]), "HEAVY":str(case["heavy"]), "LOCAL":str(case["local"]), "SERVED":str(case["served"])}
    run = subprocess.run(["zsh", "-c", prefix + tail], env=env, capture_output=True, text=True)
    self.assertEqual(run.returncode, case["status"], run.stdout + run.stderr)
    self.assertEqual([x.removeprefix("grant:") for x in run.stdout.splitlines() if x.startswith("grant:")], case["grants"])
    self.assertIn("local", run.stdout.splitlines())
 def test_custody_modes_reject_identity_and_activation_failures(self):
  source = SCRIPT.read_text()
  functions = source[source.index("check_local_publications()") : source.index("if [[ ${1:-} == --inner")]
  generated = T / "🗑️generated"
  generated.mkdir(exist_ok=True)
  with tempfile.TemporaryDirectory(dir=generated) as scratch:
   root = Path(scratch)
   stub = root / "bun"
   stub.write_text("""#!/bin/zsh
if [[ $1 == *publish-hub.ts ]]; then
 if [[ $2 == process ]]; then print -r -- $PROCESS; else print -r -- $ROBOTIC; fi
else
 print -r -- $2 >> $CALLS
 return $ACTIVATION_STATUS
fi
""".replace("return $ACTIVATION_STATUS", "exit $ACTIVATION_STATUS"))
   stub.chmod(0o755)
   for mode, process, robotic, activation, expected in [("local", "p", "r", 0, 0), ("full", "p", "r", 0, 0), ("local", "bad", "r", 0, 1), ("local", "p", "bad", 0, 1), ("local", "p", "r", 1, 1)]:
    with self.subTest(mode=mode, process=process, robotic=robotic, activation=activation):
     calls = root / "calls"
     calls.unlink(missing_ok=True)
     env = {"B":str(stub), "T":str(T), "G":str(root), "V":"case", "PROCESS":process, "ROBOTIC":robotic, "EXPECTED_PROCESS_IDENTITY":"p", "EXPECTED_ROBOTIC_IDENTITY":"r", "ACTIVATION_STATUS":str(activation), "CALLS":str(calls)}
     run = subprocess.run(["zsh", "-c", functions + ("check_local_publications" if mode == "local" else "check_publications")], env=env, capture_output=True, text=True)
     self.assertEqual(run.returncode, expected, run.stderr)
     if process == "p" and robotic == "r": self.assertEqual(calls.read_text().strip(), "--verify-local" if mode == "local" else "--verify")
     else: self.assertFalse(calls.exists())
 def test_local_and_served_checks_keep_identity_and_activation(self):
  source = SCRIPT.read_text()
  self.assertIn("check_local_publications()", source)
  local = source[source.index("check_local_publications()") : source.index("check_publications()")]
  for required in ("EXPECTED_PROCESS_IDENTITY", "EXPECTED_ROBOTIC_IDENTITY", "acceptance-five-components.py", "--verify-local"):
   self.assertIn(required, local)
  full = source[source.index("check_publications()") : source.index("if [[ ${1:-} == --inner")]
  self.assertIn("--verify", full)
  activation = ACTIVATION.read_text()
  self.assertIn('process.argv[2] !== "--verify-local"', activation)
  self.assertIn('if (process.argv[2] === "--verify")', activation)
  inner = source[source.index('if [[ ${1:-} == --inner'):source.index("preflight_only=0")]
  self.assertGreaterEqual(inner.count("check_publications || exit 1"), 4)

if __name__ == "__main__": unittest.main()

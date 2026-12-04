"""🧪 Exercise exact native registration recovery admission."""
import importlib.util
import json
from pathlib import Path
import sqlite3
import tempfile
import unittest
from unittest.mock import patch

TICKET=Path(__file__).resolve().parent
spec=importlib.util.spec_from_file_location("registration_recovery",TICKET/"watch-stdio-registration-recovery.py")
subject=importlib.util.module_from_spec(spec);spec.loader.exec_module(subject)

class RecoveryLaw(unittest.TestCase):
 def test_gate_agrees_with_sqlite(self):
  rows=json.loads((TICKET/"stdio-registration-recovery-vectors.json").read_text())
  with sqlite3.connect(":memory:") as db:
   for row in rows:
    fields=(row["owner_exited"],row["terminals"],row["decode_error"],row["source_changed"])
    found,=db.execute("SELECT ?1 AND json_array_length(?2)=1 AND json_extract(?2,'$[0]')>0 AND ?3 AND ?4",(fields[0],json.dumps(fields[1]),*fields[2:])).fetchone()
    self.assertEqual(bool(found),row["accepted"],row["name"])
    self.assertEqual(subject.admitted(*fields),row["accepted"],row["name"])

 def test_lifetime_error_is_bound_to_retirement_file(self):
  error="error[E0261]: use of undeclared lifetime name 'decode`"
  right="   --> semio-framework-value-native-decoding-0.1.0/🧰️framework/🔨️modules/🌱️value/🛬️decode/📦️packages/🦀️rust/../../♻️retirement/🦀️.rs:190:48"
  self.assertTrue(subject.lifetime_error([error,right]))
  self.assertFalse(subject.lifetime_error([error,right.replace("♻️retirement","📦️unrelated")]))
  self.assertFalse(subject.lifetime_error([error.replace("E0261","E0308"),right]))

 def test_one_corrected_registration_replaces_exact_failure(self):
  with tempfile.TemporaryDirectory(dir=TICKET/"🗑️generated") as folder:
   base=Path(folder)
   input_file=base/subject.FAILURE_SOURCE
   input_file.parent.mkdir(parents=True)
   input_file.write_text("corrected lifetime")
   out=base/"stdio-cad-current-native-proof-prior"
   out.mkdir()
   snapshot="sha256:"+"a"*64
   witness=out/"registration-source-observed.json"
   witness.write_text(json.dumps({"snapshot":snapshot}))
   (out/"registration-decode-failure-source.json").write_text(json.dumps({"snapshot":snapshot,"observationSha256":subject.native.digest(witness),"failedSourceSha256":"b"*64}))
   (base/"stdio-cad-current-native-watch-prior.log").write_text("Deferred Stdio CAD proof owner PID 11; waiting on {}\nRegistration suite exit 101; exact three laws not established\n")
   with patch.object(subject.native,"ROOT",base),patch.object(subject.native,"GENERATED",base),patch.object(subject,"alive",return_value=False),patch.object(subject.native,"run_registration",return_value=0) as register:
    command=subject.native.native_cargo()+["-p","semio-hub-stdio-cad","--test","registered_surfaces"]
    log=out/"registration.log"
    log.write_text("Command: "+json.dumps(command)+"\nerror[E0261]: use of undeclared lifetime name 'decode\nsemio-framework-value-native-decoding-0.1.0/🛬️decode/♻️retirement/🦀️.rs:190:48\nCargo proof exit 101\n")
    def recover(label):
     args=["watch","--predecessor","prior","--label",label,"--prior-owner-pid","11","--prior-wrapper-pid","12","--corrected-sha",subject.native.digest(input_file)]
     with patch("sys.argv",args):return subject.main()
    self.assertEqual(recover("first"),0)
    self.assertEqual(recover("second"),2)
    self.assertEqual(register.call_count,1)
    self.assertEqual(register.call_args.args[0],subject.native.native_cargo())
    self.assertTrue((base/"stdio-cad-registration-recovery-prior.claim.json").is_file())
    self.assertFalse((base/"stdio-cad-current-native-proof-second").exists())

if __name__=="__main__":unittest.main()

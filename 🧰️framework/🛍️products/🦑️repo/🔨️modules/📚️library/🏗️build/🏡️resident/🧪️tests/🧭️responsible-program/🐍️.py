#!/usr/bin/env python3
"""🧭️ Independent oracle of the responsible program of a launch agent. It shares no code with `responsibleProgramV1` of `../../🔐️consent/🏠️host/🟨️.mjs`: it parses each property list of the vectors `🔣️.json` with the standard library `plistlib` and takes the first `ProgramArguments` string.
usage: 🐍️.py   every vector holds (exit 0) or the first mismatch is printed (exit 1)
Python 3.9 compatible.
@see https://docs.python.org/3/library/plistlib.html"""
import json,os,plistlib,sys,unittest
HERE=os.path.dirname(os.path.abspath(__file__))
SUFFIX="/SemioFleetHost.app/Contents/MacOS/SemioFleetHost"

def vectors():
    with open(os.path.join(HERE,"🔣️.json"),encoding="utf-8") as handle: return json.load(handle)

def responsible(text):
    if text is None: return None
    try: value=plistlib.loads(text.encode("utf-8"))
    except Exception: return None
    arguments=value.get("ProgramArguments") if isinstance(value,dict) else None
    first=arguments[0] if isinstance(arguments,list) and arguments and isinstance(arguments[0],str) and arguments[0] else None
    if first is None: return None
    if first.endswith(SUFFIX): return {"kind":"host","name":"Semio Fleet Host","path":first[:-len("/Contents/MacOS/SemioFleetHost")]}
    return {"kind":"program","name":first.split("/")[-1],"path":first}

class Vectors(unittest.TestCase):
    def test_vectors(self):
        for row in vectors()["vectors"]: self.assertEqual(responsible(row["plist"]),row["expected"],row["name"])

if __name__=="__main__":
    sys.argv=[sys.argv[0]]
    unittest.main(verbosity=1)

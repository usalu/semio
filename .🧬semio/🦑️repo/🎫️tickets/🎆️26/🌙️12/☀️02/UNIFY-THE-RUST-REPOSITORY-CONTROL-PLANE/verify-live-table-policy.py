"""Compare live and snapshot table registrations through the native public command."""
from pathlib import Path
import hashlib
import json
import os
import subprocess
import sys

ticket=Path(__file__).resolve().parent
checkout=Path.cwd()
candidate, sealed, gold=(Path(p).resolve() for p in sys.argv[1:])
domain=next(checkout.glob("*/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file")).relative_to(checkout)
def policy(root):
    return json.loads((root/domain/"🔣️.json").read_bytes())
live, older=policy(checkout),policy(sealed)
assert live["tables"]!=older["tables"]
assert {k:v for k,v in older.items() if k!="tables"}=={k:v for k,v in live.items() if k!="tables"}
helper=json.loads((sealed/domain/"🧪️tests/native-table-ownership.json").read_text())["publicHelper"]["file"]
extra=next(r for r in older["tables"] if r not in live["tables"])
first=json.loads((sealed/extra["table"]).read_bytes())["suites"][0]
specific=str(Path(extra["root"])/first["files"][0])
def run(binary, lang, args):
    p=subprocess.run([binary,"--repo",sealed,"test-file","--lang="+lang,"--dry-run","--json",*args],cwd=sealed,env={**os.environ,"SEMIO_REPO_PROFILE":"1"},capture_output=True,timeout=60)
    lines=p.stderr.decode().splitlines()
    native=any("\tcli.native.served\t" in line and line.endswith("\ttest-file") for line in lines)
    assert native,(args,lines[-10:])
    meaningful=[line for line in lines if line and not line.startswith(("[profile]","Run ","repo.profile","[repo-profile]")) and "\t" not in line]
    return p.returncode,p.stdout,meaningful
for lang in ["en","de"]:
    for args in [[],[helper],[specific]]:
        expected=run(gold,lang,args);actual=run(candidate,lang,args)
        assert actual==expected,(lang,args,actual,expected)
        if args==[specific]:
            assert actual[0]==0
            routes=json.loads(actual[1])["files"]
            assert any(r["table"]==extra["id"] and r["suite"]==first["id"] for r in routes),routes
        print(lang,args,actual[0],flush=True)
print("Six byte-equivalent public native results, including the snapshot-only suite.")

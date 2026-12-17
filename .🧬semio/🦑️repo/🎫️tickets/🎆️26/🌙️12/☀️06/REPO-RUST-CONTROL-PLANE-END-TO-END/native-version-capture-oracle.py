"""🧪 Check version-probe outcomes with Python subprocesses on the neutral cases."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import time

root=next(Path(".").glob("🧰*/🛍*/🦑*/🔨*/📚*/🏗*/🧰*native-tools/🧪*"))
rows=json.loads((root/"owned-version-capture.json").read_text())
child="""import json, pathlib, sys, time
r=json.loads(sys.argv[1])
if r['cancel_after_start']:
 pathlib.Path('running').touch()
 time.sleep(r['delay_ms']/1000)
print(r['marker'], end='x'*r['output_bytes'])
"""
with tempfile.TemporaryDirectory(dir=Path(__file__).parent/"🗑️generated",prefix="vc-") as directory:
    for row in rows:
        marker=Path(directory,"running")
        marker.unlink(missing_ok=True)
        with subprocess.Popen([sys.executable,"-c",child,json.dumps(row)],cwd=directory,stdout=subprocess.PIPE) as proc:
            if row["cancel_after_start"]:
                end=time.monotonic()+1
                while not marker.is_file() and time.monotonic()<end:
                    time.sleep(.005)
                assert marker.is_file() and proc.poll() is None
                proc.terminate()
                proc.wait(timeout=1)
                outcome="cancelled"
            else:
                output=proc.stdout.read(65537)
                if len(output)>65536:
                    proc.terminate()
                    proc.wait(timeout=1)
                    outcome="output-limit"
                else:
                    assert proc.wait(timeout=1)==0 and output.decode()==row["marker"]
                    outcome="complete"
        assert outcome==row["expected"], row
        print(outcome)

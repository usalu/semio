"""🕰 Compare native process observations with system process tables and a SQLite clock comparator."""
import datetime
import json
import os
from pathlib import Path
import re
import sqlite3
import subprocess
import sys
import time

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
probe = generated / "kernel-owner-probe"
target = generated / "entry/debug"
rustc = subprocess.check_output(["rustup","which","rustc"],text=True).strip()
subprocess.run([rustc,"--edition=2021",ticket/"kernel-owner-probe.rs","--extern",f"semio_framework_process_identity={target}/libsemio_framework_process_identity.rlib","-L",f"dependency={target}/deps","-o",probe],check=True)
env = dict(os.environ, LC_ALL="C", TZ="UTC")
table = sqlite3.connect(":memory:")
boot = subprocess.check_output(["sysctl","-n","kern.boottime"],text=True)
boot_ms = int(re.search(r"sec = (\d+)",boot)[1])*1000
results = []
with subprocess.Popen([sys.executable,"-c","import sys;sys.stdin.read()"],stdin=subprocess.PIPE) as child:
    for pid in [os.getpid(),child.pid]:
        birth = subprocess.check_output(["ps","-p",str(pid),"-o","lstart="],text=True,env=env).strip()
        expected_ms = int(datetime.datetime.strptime(birth,"%a %b %d %H:%M:%S %Y").replace(tzinfo=datetime.timezone.utc).timestamp()*1000)
        row = subprocess.check_output([probe,str(pid)],text=True).split()
        observed_pid,start,anchor,now = map(int,row)
        assert table.execute("select ? = ? and abs(? - ?) <= 1000 and abs(? - ?) <= 3000 and ? <= ?",(observed_pid,pid,start,expected_ms,anchor,boot_ms,start,now)).fetchone()[0],(row,birth,boot)
        results.append(dict(pid=pid,startMs=start,bootAtMs=anchor,nowMs=now,psStartMs=expected_ms,sysctlBootMs=boot_ms))
    child.stdin.close()
    child.wait(timeout=5)
    assert subprocess.check_output([probe,str(child.pid),"0"],text=True).splitlines()==[f"{child.pid} unknown","0 unknown"]
(generated/"routes/physical-process-identity.json").write_text(json.dumps(results,indent=2)+"\n")
print([(r["startMs"]-r["psStartMs"],r["bootAtMs"]-r["sysctlBootMs"]) for r in results])

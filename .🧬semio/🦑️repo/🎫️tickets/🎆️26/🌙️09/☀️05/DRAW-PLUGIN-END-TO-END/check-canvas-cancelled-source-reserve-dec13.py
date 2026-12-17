"""🧪 Exercise reserved Source stock with the actual retained dispatch and budget book."""
from pathlib import Path
import re
import sqlite3
import subprocess

ticket=Path(__file__).resolve().parent
runner=ticket/'check-canvas-job-receipt-crates-dec13.py'
body=runner.read_text()
old='check-canvas-job-receipt-original-caller-dec13.rs'
assert body.count(old)==1
call='subprocess.run([str(target),"--nocapture"],check=True)'
assert body.count(call)==1
body=body.replace(call,'report=subprocess.run([str(target),"--nocapture"],check=True,text=True,capture_output=True)')
scope={"__file__":str(runner)}
exec(compile(body.replace(old,'check-canvas-cancelled-source-reserve-dec13.rs'),str(runner),'exec'),scope)
report=scope["report"]
print(report.stdout,end='')
print(report.stderr,end='')
matches=re.search(r"CANCEL_RESERVE_BALANCE (\d+) (\d+) (\d+) (\d+) (\d+) (\d+) (\d+) (\d+)",report.stdout)
stock,spent,held,settled,ending_held,work,held_work,ending_work=map(int,matches.groups())
with sqlite3.connect(':memory:') as oracle:
    actual=oracle.execute('select (? - ? - ?) - (? - ? - ?), ? - (? - ?)',
                          (stock,settled,ending_held,stock,spent,held,held_work,ending_work,work)).fetchone()
    assert actual==(1<<20,128)
print('SQLite matched actual restored copy and work stock',actual,sqlite3.sqlite_version,flush=True)

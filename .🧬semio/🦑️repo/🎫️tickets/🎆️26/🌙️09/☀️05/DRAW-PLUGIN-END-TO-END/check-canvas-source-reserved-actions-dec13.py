"""🧪 Exercise actual held Source stock during successful and failed child retirement."""
from pathlib import Path
import re
import sqlite3

ticket=Path(__file__).resolve().parent
runner=ticket/'check-canvas-job-receipt-crates-dec13.py'
script=runner.read_text()
old='check-canvas-job-receipt-original-caller-dec13.rs'
assert script.count(old)==1
script=script.replace(old,'check-canvas-source-reserved-actions-dec13.rs')
anchor='        target=scratch/("caller.exe" if sys.platform=="win32" else "caller")'
assert script.count(anchor)==1
script=script.replace(anchor,'''        digest=known["semio_framework_value"]
        value=cache/"semio-framework-value"/digest/"out"/("libsemio_framework_value-"+digest)
        with rsp.open("a") as sink:
            for ext in (".rmeta",".rlib"):
                sink.write("--extern\\nsemio_framework_value="+str(value.with_suffix(ext))+"\\n")
'''+anchor,1)
call='subprocess.run([str(target),"--nocapture"],check=True)'
assert script.count(call)==1
script=script.replace(call,'report=subprocess.run([str(target),"--nocapture"],text=True,capture_output=True)')
scope={"__file__":str(runner)}
exec(compile(script,str(runner),"exec"),scope)
print(scope["report"].stdout,end='')
print(scope["report"].stderr,end='')
scope["report"].check_returncode()
native=scope["report"].stdout
match=re.search(r"PAID_RETIREMENT_BALANCE (\d+) (\d+) (\d+) (\d+) (\d+) (\d+)",native)
held_start,held_end,spent_start,spent_end,work_start,work_end=map(int,match.groups())
with sqlite3.connect(':memory:') as oracle:
    change=oracle.execute('select ? - ?, ? - ?, ? - ?',
        (held_start,held_end,spent_end,spent_start,work_end,work_start)).fetchone()
    assert change[0]==change[1] and change[0]>=32 and change[2]==3
print('SQLite matched the actual held normal-retirement debit and Work',change,sqlite3.sqlite_version)

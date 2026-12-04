"""🧪️ Verify deferred watcher input and test receipt guards without starting a watcher."""
import contextlib
import io
import json
from pathlib import Path
import runpy
import sqlite3
import sys

HERE=Path(__file__).resolve().parent
sys.path.insert(0,str(HERE))
contract=json.loads((HERE/"watcher-arguments-cases.json").read_text())
shared=runpy.run_path(str(HERE/"watch_priority_owners.py"))
shell=runpy.run_path(str(HERE/"watch-cad-shell-cancellation-law.py"))
for row in contract["arguments"]:
    try:
        with contextlib.redirect_stderr(io.StringIO()):shared["parse_watch_args"](row["args"])
        ok=True
    except SystemExit:ok=False
    assert ok is row["valid"],row["name"]
with sqlite3.connect(":memory:") as db:
    for row in contract["counts"]:
        value={"version":1,"status":"passed","files":[{"file":str(shell["TEST"]),"mode":"vitest","status":"passed","pass":row["pass"],"fail":row["fail"]}]}
        sql=db.execute("select json_type(?,'$.pass')='integer' and json_extract(?,'$.pass')>0 and json_type(?,'$.fail')='integer' and json_extract(?,'$.fail')=0",[json.dumps(row)]*4).fetchone()[0]
        assert bool(sql) is row["valid"]
        assert shell["exact_vitest_pass"](value) is row["valid"],row
for filename in ["watch-cad-cargo-lock-proof.py","watch-stdio-cad-descriptor.py","watch-menu-owner-sweep.py","watch-cad-shell-cancellation-law.py"]:
    text=(HERE/filename).read_text()
    parser_call = "parse_watch_args(remaining)" if filename == "watch-cad-cargo-lock-proof.py" else "parse_watch_args()"
    assert parser_call in text and "args.label" in text and "dict(priority)" in text,filename
    assert "OWNERS" not in text,filename
from types import SimpleNamespace
probe=shared["alive"]
original=probe.__globals__["os"]
try:
    for error,expected in [(None,True),(ProcessLookupError(),False),(PermissionError(),True),(OSError(),True)]:
        def kill(_pid,_signal):
            if error is not None:raise error
        probe.__globals__["os"]=SimpleNamespace(name="posix",kill=kill)
        assert probe(42) is expected
finally:probe.__globals__["os"]=original
print("validated",len(contract["arguments"]),"argument and",len(contract["counts"]),"receipt vectors; four watcher owners and conservative liveness")

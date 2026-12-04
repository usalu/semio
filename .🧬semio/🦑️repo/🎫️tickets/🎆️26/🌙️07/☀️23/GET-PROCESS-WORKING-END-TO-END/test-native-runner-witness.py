"""🧪 Compare native runner witnesses against an independent SQLite oracle."""
import json
from pathlib import Path
import runpy
import sqlite3
import subprocess
from tempfile import TemporaryDirectory
from unittest.mock import patch

HERE = Path(__file__).resolve().parent
runner = runpy.run_path(str(HERE / "recover-native-runner-loss-2026-12-04.py"))
cases = {case[0]: case for case in runner["CASES"]}
db = sqlite3.connect(":memory:")
db.execute("create table line (value text)")
for fixture in json.loads((HERE / "native-runner-witness-cases.json").read_text()):
    db.execute("delete from line")
    db.executemany("insert into line values (?)", [(line,) for line in fixture["log"].splitlines()])
    summary = db.execute("select value from line where value glob ?", ("test result: ok. [0-9]* passed; 0 failed;*",)).fetchall()
    failed = db.execute("select count(*) from line where value glob ? or value glob ?", ("test result: FAILED.*", "test * ... FAILED")).fetchone()[0]
    passing = [row[0][5:-7] for row in db.execute("select value from line where value glob ?", ("test * ... ok",))]
    count = int(summary[0][0].split()[3]) if len(summary) == 1 else 0
    case = cases[fixture["case"]]
    witness = count > 0 and count == len(passing) and not failed
    if fixture["case"] != "metal":
        witness = witness and count == 1 and (passing[0] == case[-1] or passing[0].endswith("::" + case[-1]))
    expected = not fixture["exit"] and witness
    assert expected == fixture["expected"], fixture
    assert runner["valid_witness"](case, fixture["exit"], fixture["log"]) == expected, fixture
assert runner["selection"]([]) == ("native-runner-loss-recovery-2026-12-04", runner["CASES"])
assert runner["selection"](["graph-recheck"])[1] == runner["CASES"][:2]
name, selected = runner["selection"](["--tag", "retry-history-metal", "--case", "history-capability", "--case", "metal"])
assert name == "retry-history-metal" and [case[0] for case in selected] == ["history-capability", "metal"]
assert "--lib" in runner["command_for"](cases["metal"]) and "--test" not in runner["command_for"](cases["metal"])
for arguments in (["--case", "metal"], ["--tag", "../escape"], ["--tag", "retry", "--case", "metal", "--case", "metal"]):
    try:
        runner["selection"](arguments)
    except SystemExit as error:
        assert error.code == 2
    else:
        raise AssertionError(arguments)
fixtures = json.loads((HERE / "native-runner-witness-cases.json").read_text())
with TemporaryDirectory(dir=HERE / "🗑️generated") as directory:
    def fake_run(command, **options):
        options["stdout"].write(fixtures[2]["log"])
        return subprocess.CompletedProcess(command, 0)
    with patch.object(runner["run_case"].__globals__["subprocess"], "run", fake_run):
        assert runner["run_case"](Path(directory), {}, cases["history-capability"]) == 1
print("Witness fixtures, scoped selection and zero-test rejection passed")

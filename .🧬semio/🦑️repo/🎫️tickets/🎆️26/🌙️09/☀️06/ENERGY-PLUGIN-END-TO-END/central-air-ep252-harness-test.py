"""🧪 Exercise the EnergyPlus fixture harness with synthetic SQLite samples."""

import runpy
import sqlite3
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
ORACLE = runpy.run_path(str(HERE / "central-air-ep252-oracle.py"))
FAN = ("CENTRAL FAN", "FAN ELECTRICITY RATE")
HEAT = ("CENTRAL HEATER", "HEATING COIL HEATING RATE")
ELECTRIC = ("CENTRAL HEATER", "HEATING COIL ELECTRICITY RATE")
MASS = "SYSTEM NODE MASS FLOW RATE"


def rejected(function, *args, message):
    """🛑 Verify that a bad observation fails at the relevant check."""
    try:
        function(*args)
    except AssertionError as error:
        assert message in str(error), error
    else:
        raise AssertionError("an invalid observation was accepted")


base = Path(sys.argv[1]).read_text(encoding="utf-8")
fragment = (HERE / "central-air-ep252.idfpart").read_text(encoding="utf-8")
cases = ORACLE["inputs"](base, fragment)
assert cases["on"].endswith(fragment.replace("@RUN@", "1"))
assert cases["off"].endswith(fragment.replace("@RUN@", "0"))
assert "@RUN@" not in cases["on"] and "@RUN@" not in cases["off"]
rejected(ORACLE["inputs"], base.replace("Version,25.2;", "Version,24.2;"), fragment, message="EnergyPlus 25.2")

flow = 0.6
fan = 250.0
heat = 1200.0
inlet = 20000.0
fan_out = inlet + fan / flow
on = {
    FAN: fan, HEAT: heat, ELECTRIC: heat,
    ("CENTRAL SUPPLY INLET", MASS): flow,
    ("CENTRAL SUPPLY INLET", "SYSTEM NODE STANDARD DENSITY VOLUME FLOW RATE"): 0.5,
    ("CENTRAL FAN OUTLET", MASS): flow,
    ("CENTRAL COIL OUTLET", MASS): flow,
    ("CENTRAL ZONE INLET", MASS): flow,
    ("CENTRAL SUPPLY INLET", "SYSTEM NODE ENTHALPY"): inlet,
    ("CENTRAL FAN OUTLET", "SYSTEM NODE ENTHALPY"): fan_out,
    ("CENTRAL COIL OUTLET", "SYSTEM NODE ENTHALPY"): fan_out + heat / flow,
    ("CENTRAL COIL OUTLET", "SYSTEM NODE SETPOINT TEMPERATURE"): 32.0,
    ("CENTRAL COIL OUTLET", "SYSTEM NODE TEMPERATURE"): 32.0,
}

generated = HERE / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="ep252-harness-", dir=generated) as work:
    database = Path(work) / "samples.sql"
    with sqlite3.connect(database) as db:
        db.executescript("""
            CREATE TABLE Time (TimeIndex INTEGER, WarmupFlag INTEGER, IntervalType INTEGER);
            CREATE TABLE ReportDataDictionary (ReportDataDictionaryIndex INTEGER, KeyValue TEXT, Name TEXT);
            CREATE TABLE ReportData (ReportDataDictionaryIndex INTEGER, TimeIndex INTEGER, Value REAL);
            INSERT INTO Time VALUES (1, 0, -1), (2, 1, -1), (3, 0, 1);
        """)
        for index, ((key, name), number) in enumerate(on.items(), start=1):
            db.execute("INSERT INTO ReportDataDictionary VALUES (?, ?, ?)", (index, key.lower(), name.lower()))
            db.execute("INSERT INTO ReportData VALUES (?, 1, ?), (?, 2, -999), (?, 3, -999)", (index, number, index, index))
    rows = ORACLE["load_rows"](database)
    assert rows == {1: on}
    assert ORACLE["check_on"](rows) == (1, 1)
    failed = dict(on)
    failed[FAN] = 170
    rejected(ORACLE["check_on"], {1: failed}, message="fan electrical power")
    failed[FAN] = float("nan")
    rejected(ORACLE["check_on"], {1: failed}, message="nonfinite detailed series")
    del failed[FAN]
    rejected(ORACLE["check_on"], {1: failed}, message="missing detailed series")
    with sqlite3.connect(database) as db:
        db.execute("INSERT INTO ReportData VALUES (1, 1, 250)")
    rejected(ORACLE["load_rows"], database, message="duplicate series")
    off = {identity: 0.0 for identity in (FAN, HEAT, ELECTRIC, ("CENTRAL ZONE INLET", MASS))}
    ORACLE["check_off"]({1: off})
    off[FAN] = 25.0
    rejected(ORACLE["check_off"], {1: off}, message="off Fan Electricity Rate")

print("Paired IDF inputs and synthetic SQLite reporting and balance cases passed.")

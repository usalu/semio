from pathlib import Path
import json
import sqlite3

data = json.loads((Path(__file__).parent / "serial-fleet-policy-fixture.json").read_text())
assert data["version"] == 1
margin, ordinary = data["marginPercent"], data["ordinaryPeak"]
db = sqlite3.connect(":memory:")
checked = 0
for row in data["cases"]:
    serial = row["serial_peak"]
    serial_ok = row["fair_slots"] == 0 and row["serial_slots"] is not None and row["serial_slots"] > 0 and row["linked"] and all(row[x] for x in ("attested", "source_match", "command_match", "toolchain_match", "linker_match", "worker_capable")) and isinstance(serial, int) and not isinstance(serial, bool) and serial > 0
    py_mode = "local" if not row["offload"] else "fair" if row["fair_slots"] is not None and row["fair_slots"] > 0 else "serial" if serial_ok else "local"
    py_peak = (serial * (100 + margin) + 99) // 100 if py_mode == "serial" else ordinary
    result = db.execute("""SELECT CASE WHEN NOT :offload THEN 'local'
        WHEN :fair_slots > 0 THEN 'fair'
        WHEN :fair_slots = 0 AND :serial_slots > 0 AND :linked AND :attested
         AND :source_match AND :command_match AND :toolchain_match AND :linker_match
         AND :worker_capable AND :serial_peak > 0 THEN 'serial'
        ELSE 'local' END""", row).fetchone()[0]
    sql_peak = db.execute("SELECT CASE WHEN ? = 'serial' THEN ( ? * (100 + ?) + 99 ) / 100 ELSE ? END", (result, serial, margin, ordinary)).fetchone()[0]
    assert (py_mode, py_peak) == (result, sql_peak) == (row["expected"], row["peak"]), row["name"]
    checked += 1
print(f"Verified {checked} fail-closed serial fallback cases against SQLite.")

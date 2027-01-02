"""🌬️ Run the pinned one-day wall and all-exterior EnergyPlus cases under repo capacity admission."""
from hashlib import sha256
import json
import math
from pathlib import Path
import re
import sqlite3
import subprocess
import tempfile

ticket = Path(__file__).resolve().parent
root = ticket / "🗑️generated" / "wall-oracle"
runtime = ticket / "🗑️generated" / "energyplus-oracle" / "runtime" / "energyplus"
workspace = ticket.parents[6]
weather = workspace / "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🌦️denver-tmy/🌦️.epw"
evidence = json.loads((root / "geometry.json").read_text())
fixture = json.loads((ticket / "ventilation-authored-fixture.json").read_text())
assert sha256(weather.read_bytes()).hexdigest() == evidence["weatherSha256"]
version = subprocess.run([str(runtime), "--version"], check=True, capture_output=True, text=True, timeout=10)
assert re.search(r"^EnergyPlus,\s*Version\s+25\.2\.0(?:-[0-9a-f]{7,40})?\s*$", version.stdout + version.stderr, re.MULTILINE)

def hourly(db, name, key):
    query = """
    SELECT Time.Hour, ReportData.Value FROM ReportData
    JOIN ReportDataDictionary USING (ReportDataDictionaryIndex)
    JOIN Time USING (TimeIndex)
    WHERE ReportDataDictionary.Name = ? AND ReportDataDictionary.KeyValue = ?
    AND Time.Month = 1 AND Time.Day = 3 AND COALESCE(Time.WarmupFlag, 0) = 0
    ORDER BY Time.TimeIndex
    """
    return db.execute(query, (name, key)).fetchall()

summaries = {}
for key in ("wall", "all"):
    source = root / (key + ".epJSON")
    assert sha256(source.read_bytes()).hexdigest() == evidence["inputs"][key]
    output = Path(tempfile.mkdtemp(prefix="run-" + key + "-", dir=root))
    result = subprocess.run([str(runtime), "-w", str(weather), "-d", str(output), str(source)], capture_output=True, text=True, timeout=180)
    (output / "process.log").write_text(result.stdout + result.stderr)
    if result.returncode:
        raise RuntimeError((output / "eplusout.err").read_text())
    with sqlite3.connect(output / "eplusout.sql") as db:
        schedule = hourly(db, "Schedule Value", "SCHEDULE 7")
        flow = hourly(db, "Zone Infiltration Standard Density Volume Flow Rate", "ZONE")
    expected_schedule = fixture["native"]["schedule"]
    assert schedule == list(zip(range(1, 25), expected_schedule)), schedule
    assert [row[0] for row in flow] == list(range(1, 25)), flow
    expected = evidence[key + "Expected"]
    for (hour, actual), fraction in zip(flow, expected_schedule):
        assert math.isfinite(actual) and math.isclose(actual, expected * fraction, abs_tol=1e-8), (key, hour, actual, expected * fraction)
    summaries[key] = {"expectedM3s": expected, "hourly": flow}
(root / "result.json").write_text(json.dumps(summaries, indent=2) + "\n")
print(json.dumps(summaries, indent=2))

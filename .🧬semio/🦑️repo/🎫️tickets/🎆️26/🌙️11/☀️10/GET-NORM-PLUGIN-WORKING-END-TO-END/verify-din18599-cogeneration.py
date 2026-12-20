"""⚡️ Independently checks the authored annual cogeneration vectors with SQLite."""
import csv
import math
import sqlite3
from pathlib import Path

path = Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/⚡️cogeneration/annual.cases.tsv")
db = sqlite3.connect(":memory:")
sql = """WITH input(delivered,network,share,ratio,chp_eff,peak_eff) AS (VALUES(?,?,?,?,?,?)),
plant AS (SELECT delivered/network AS heat,share,ratio,chp_eff,peak_eff FROM input),
split AS (SELECT heat*share AS chp,heat*(1-share) AS peak,ratio,chp_eff,peak_eff FROM plant)
SELECT chp,peak,chp*ratio,(chp+chp*ratio)/chp_eff,peak/peak_eff FROM split"""
with path.open(encoding="utf-8") as stream:
    rows = list(csv.DictReader(stream, delimiter="|"))
for row in rows:
    delivered, network, share, ratio, chp_eff, peak_eff = (float(row[k]) for k in ("delivered","network","share","ratio","chp_eff","peak_eff"))
    valid = row["heat_led"] == "1" and bool(row["reference"].strip()) and math.isfinite(delivered) and delivered >= 0 and math.isfinite(ratio) and ratio >= 0 and 0 <= share <= 1 and all(0 < x <= 1 for x in (network,chp_eff,peak_eff))
    result = db.execute(sql, (delivered,network,share,ratio,chp_eff,peak_eff)).fetchone() if valid else None
    valid = valid and all(x is not None and math.isfinite(x * 3_600_000) for x in result)
    if not row["chp_heat"]:
        assert not valid, row["case"]
        continue
    assert valid, row["case"]
    expected = [float(row[k]) for k in ("chp_heat","peak_heat","electricity","chp_fuel","peak_fuel")]
    assert all(math.isclose(a,b,rel_tol=1e-10,abs_tol=1e-10) for a,b in zip(result,expected)), row["case"]
print(f"Verified {len(rows)} annual cogeneration vectors with SQLite.")

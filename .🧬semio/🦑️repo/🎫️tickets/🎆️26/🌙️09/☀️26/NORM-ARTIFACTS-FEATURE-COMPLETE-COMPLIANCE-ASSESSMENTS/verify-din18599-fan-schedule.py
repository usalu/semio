from pathlib import Path
import csv
import math
import sqlite3
import subprocess
import sys
import tempfile

ticket, source, fixture, rustc = map(Path, sys.argv[1:])
production = source.read_text().split("pub fn zone_fan_schedule", 1)[1]
production = "pub fn zone_fan_schedule" + production.split("/// ⚡", 1)[0]
rows = list(csv.DictReader(fixture.open(), delimiter="\t"))
prefix = """
#[derive(Clone, Copy)]
enum UsageProfile { Office, School, WFH }
enum FanOperatingSchedule { IndividualOffice2018, GroupOffice2018, ClassroomOrKindergarten2018 }
pub struct ThermalZone { usage_profile: UsageProfile, fan_schedule: Option<FanOperatingSchedule>, volume_m3: f64 }
struct Din18599Snapshot { zones: Vec<ThermalZone> }
struct Profile { fan_hours_a: f64 }
fn usage_profile_row(usage: UsageProfile) -> Profile {
    Profile { fan_hours_a: match usage { UsageProfile::Office => 2500.0, UsageProfile::School => 2000.0, UsageProfile::WFH => 5000.0 } }
}
"""
expressions = []
for row in rows:
    schedule = row["schedule"]
    value = "None" if schedule == "None" else f"Some(FanOperatingSchedule::{schedule})"
    expressions.append(f"ThermalZone {{ usage_profile: UsageProfile::{row['usage']}, fan_schedule: {value}, volume_m3: 1.0 }}")
body = """
fn main() {
    let mut zones = vec![CASES];
    for zone in &zones {
        println!("{}", zone_fan_hours_a(zone));
    }
    zones.truncate(3);
    zones[0].volume_m3 = 30.0;
    zones[1].volume_m3 = 20.0;
    zones[2].volume_m3 = 50.0;
    println!("{}", fan_operating_hours_weighted(&Din18599Snapshot { zones }));
}
""".replace("CASES", ",\n".join(expressions))

with sqlite3.connect(":memory:") as engine:
    expected = []
    for row in rows:
        day = int(row["hours_per_day"]) if row["hours_per_day"] else None
        year = int(row["days_per_year"]) if row["days_per_year"] else None
        hours, = engine.execute("SELECT COALESCE(? * ?, ?)", (day, year, int(row["generic_hours"]))).fetchone()
        assert hours == int(row["effective_hours"])
        expected.append(hours)
    mixed, = engine.execute("""WITH zones(hours,volume) AS (VALUES (?,30),(?,20),(?,50))
                               SELECT SUM(hours * volume) / SUM(volume * 1.0) FROM zones""", expected[:3]).fetchone()
    expected.append(mixed)

with tempfile.TemporaryDirectory(dir=ticket / "🗑️generated") as work:
    harness = Path(work) / "fan.rs"
    binary = Path(work) / "fan"
    harness.write_text(prefix + production + body)
    subprocess.run([rustc, "--edition", "2024", "-o", binary, harness], check=True)
    actual = [float(value) for value in subprocess.check_output([binary], text=True).splitlines()]
    assert len(actual) == len(expected)
    assert all(math.isclose(left, right, rel_tol=1e-12) for left, right in zip(actual, expected)), (actual, expected)
print(f"Production fan schedule and SQLite agreed on {len(rows)} zones and a volume-weighted mixture ({mixed:g} h/year).")

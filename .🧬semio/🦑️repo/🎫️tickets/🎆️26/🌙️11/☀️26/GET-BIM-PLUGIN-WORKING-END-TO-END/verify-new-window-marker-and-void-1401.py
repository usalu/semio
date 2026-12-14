"""🪟 Check void traversal and canonical window marker ordering."""
import sqlite3

db = sqlite3.connect(":memory:")
db.executescript("""
create table openings(ordinal integer primary key, kind text);
insert into openings values (14, 'Window'), (15, 'Void'), (16, 'Window'), (17, 'Door');
create table markers(shift integer primary key, label text);
insert into markers values
 (0, 'Pset_WindowCommon.ThermalTransmittance'),
 (1, 'Pset_WindowCommon.GlazingAreaFraction'),
 (2, 'Pset_DoorWindowGlazingType.SolarHeatGainTransmittance');
""")
for prior, current, expected in [(14, 16, True), (14, 17, False), (14, 15, False), (16, 16, False), (16, 17, True), (10, 16, False)]:
    result, = db.execute("""
      select :old < :new
        and (select kind in ('Window', 'Door') from openings where ordinal = :new)
        and (select count(*) from openings where ordinal > :old and ordinal < :new and kind = 'Void') = :new - :old - 1
    """, {"old": prior, "new": current}).fetchone()
    assert bool(result) == expected
therm = "Pset_WindowCommon.ThermalTransmittance"
glaze = "Pset_WindowCommon.GlazingAreaFraction"
solar = "Pset_DoorWindowGlazingType.SolarHeatGainTransmittance"
expected = ["", therm, glaze, f"{therm},{glaze}", solar, f"{therm},{solar}", f"{glaze},{solar}", f"{therm},{glaze},{solar}"]
for mask, text in enumerate(expected):
    value, = db.execute("select coalesce(group_concat(label), '') from (select label from markers where (1 << shift) & ? order by shift)", (mask,)).fetchone()
    assert value == text
print("6 gap cases and all 8 marker bitsets")

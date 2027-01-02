"""📐️ Independent zone geometry and EnergyPlus reference oracle."""
from collections import Counter
import json
from pathlib import Path
import sqlite3
import sys

law = json.loads(Path(sys.argv[1]).read_text())
model, expected = law["epjson"], law["expected"]
db = sqlite3.connect(":memory:")
db.execute("create table names(kind text, ordinal integer, name text, body text)")
for kind, rows in model.items():
    db.executemany("insert into names values (?,?,?,?)", [
        (kind, position, name, json.dumps(body))
        for position, (name, body) in enumerate(rows.items())
    ])


def resolve(kind, name, zone_alias=False):
    row = db.execute(
        """select name, body from names where kind=? and
           (name=? collate nocase or (? and name || '_Space' = ? collate nocase))
           order by ordinal limit 1""",
        (kind, name, zone_alias, name)
    ).fetchone()
    return row[0], json.loads(row[1])


shell = model["BuildingSurface:Detailed"]
axes = ["vertex_x_coordinate", "vertex_y_coordinate", "vertex_z_coordinate"]
rings = [[tuple(vertex[axis] for axis in axes) for vertex in face["vertices"]] for face in shell.values()]
edges = Counter(tuple(sorted((left, right))) for ring in rings for left, right in zip(ring, ring[1:] + ring[:1]))
assert len(rings) == 6 and len(edges) == 12 and set(edges.values()) == {2}
bounds = [max(values) - min(values) for values in zip(*(point for ring in rings for point in ring))]
floor = bounds[0] * bounds[1]
assert floor * bounds[2] == expected["zoneVolumes"]["Base"]
assert model["Zone"]["Base_Space"]["volume"] == expected["zoneVolumes"]["Base_Space"]
counts = Counter(space["zone_name"] for space in model["Space"].values())
for name, space in model["Space"].items():
    owner = space["zone_name"]
    implied = floor if counts[owner] == 1 and owner == "Base" else 0
    assert space.get("floor_area", implied) == expected["spaceAreas"][name]

target_key = "zone_or_zonelist_or_space_or_spacelist_name"
people = model["People"]
office, _ = resolve("Space", people["Office count"][target_key])
assert office == "Base office"
density = people["Office count"]["number_of_people"] / floor + people["Additional density"]["people_per_floor_area"]
assert abs(density - expected["peopleDensity"]["Base"]) < 1e-12
light = model["Lights"]["Alias total"]
lit_zone, _ = resolve("Zone", light[target_key], True)
assert lit_zone == "Base"
assert light["lighting_level"] / floor == expected["lightingByZone"][lit_zone]
plug = model["ElectricEquipment"]["People plugs"]
_, selected = resolve("ZoneList", plug[target_key])
active_density = {"Base": density}
for member in selected["zones"]:
    zone, _ = resolve("Zone", member["zone_name"], True)
    assert abs(plug["watts_per_person"] * active_density.get(zone, 0) - expected["equipmentByZone"][zone]) < 1e-12

control = model["ZoneControl:Thermostat"]["Control"]
assert resolve("Zone", control["zone_or_zonelist_name"], True)[0] == expected["thermostatZone"]
assert resolve("ThermostatSetpoint:DualSetpoint", control["control_1_name"])[1]["heating_setpoint_temperature_schedule_name"] == "Heat"
connection = model["ZoneHVAC:EquipmentConnections"]["Connections"]
assert resolve("Zone", connection["zone_name"], True)[0] == expected["idealLoadsZone"]
_, equipment = resolve("ZoneHVAC:EquipmentList", connection["zone_conditioning_equipment_list_name"])
_, system = resolve("ZoneHVAC:IdealLoadsAirSystem", equipment["equipment"][0]["zone_equipment_name"])
assert system["maximum_sensible_heating_capacity"] == expected["heatingCapacityW"]
print("SQLite and closed-prism geometry confirmed zone volume, floor areas, gain densities, alias order and HVAC ownership.")

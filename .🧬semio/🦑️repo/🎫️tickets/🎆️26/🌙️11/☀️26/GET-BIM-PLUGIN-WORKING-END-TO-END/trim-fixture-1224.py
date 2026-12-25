"""🧷️ Writes the fixture of a curtain wall and a wall sweep whose profile is a family, with expected values computed here by hand (area times length), in the live tree and in ccx."""
import json, os

ROOT = "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/💡️inferences/🧬️families"
TREES = ["/Users/ueli/Documents/semio", os.path.expanduser("~/.frz/ccx")]
with open(f"{TREES[1]}/{ROOT}/🏛️frame/📸️snapshot/🔣️.json") as file:
    model = json.load(file)

B, H = 0.1, 0.06
AREA = B * H
LENGTH, HEIGHT, BAY = 6.0, 3.0, 2.0
DENSITY = model["materials"]["m-steel"]["density"]

verticals = [(min(max(k * BAY, B / 2), LENGTH - B / 2)) for k in range(4)]
clear = sum((b - B / 2) - (a + B / 2) for a, b in zip(verticals, verticals[1:]))
border = {"count": 2 + 2 * 3, "length": 2 * HEIGHT + 2 * clear}
interior = {"count": 2, "length": 2 * HEIGHT}
mullion_volume = AREA * (border["length"] + interior["length"])

RUN = 8.0
sweep_volume = AREA * RUN

model["walls"]["w-lone"] = {"storey": "st-first", "wall_type": "wt-300", "axis": {"Line": {"start": {"x": 0, "y": 20}, "end": {"x": RUN, "y": 20}}}, "location": "Center", "base_offset": 0, "top": {"Unconnected": {"height": 3}}, "phase": "New", "name": "Lone"}
model["curtain_wall_types"] = {"cwt-rhs": {"name": "RHS facade", "u_grid": {"Spacing": {"spacing": BAY}}, "v_grid": {"Spacing": {"spacing": HEIGHT}}, "interior_mullion": {"Family": {"family": "fam-rhs"}}, "border_mullion": {"Family": {"family": "fam-rhs"}}, "panel": "Glass", "panel_material": "m-oak", "mullion_material": "m-steel"}}
model["curtain_walls"] = {"cw-rhs": {"storey": "st-first", "curtain_wall_type": "cwt-rhs", "axis": {"Line": {"start": {"x": 0, "y": 10}, "end": {"x": LENGTH, "y": 10}}}, "base_offset": 0, "top": {"Unconnected": {"height": HEIGHT}}, "u_grid": None, "v_grid": None, "phase": "New", "name": "Facade"}}
model["wall_sweeps"] = {"sweep-rhs": {"host": "w-lone", "side": "Left", "profile": {"Family": {"family": "fam-rhs"}}, "height": 0, "inset": 0, "material": "m-steel", "name": "Rail"}}
for key in ("u_grid", "v_grid"):
    del model["curtain_walls"]["cw-rhs"][key]

expected = {
    "section_area": AREA,
    "curtain": {"interior": interior, "border": border, "volume": mullion_volume, "mass": mullion_volume * DENSITY},
    "sweep": {"length": RUN, "width": B, "height": H, "visible_outline": B + H + B, "volume": sweep_volume, "mass": sweep_volume * DENSITY},
}

for tree in TREES:
    for name, value in (("📸️snapshot", model), ("💯️expected", expected)):
        folder = f"{tree}/{ROOT}/🧷️trim/{name}"
        os.makedirs(folder, exist_ok=True)
        with open(f"{folder}/🔣️.json", "w") as file:
            json.dump(value, file, ensure_ascii=False, indent=2)
            file.write("\n")
print(json.dumps(expected))

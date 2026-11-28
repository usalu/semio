import re, sys
path = sys.argv[1]
src = open(path).read()
head, body = src.split("pub fn demo_mutation_cases() -> Vec<En1998Mutation> {", 1)
body, tail = body.split("\n    ]\n}\n", 1)
entries = re.split(r"(?m)^(?=        En1998Mutation::)", body)
VALUE = {"building-1": "bldg-office", "foundation-1": "fd-1", "assessment-1": "as-1", "member-1": "col-c1", "pier-1": "pier-1", "bridge-1": "br-1",
         "storey-1": "s1", "diaphragm-1": "dia-1", "tank-1": "tk-1", "silo-1": "si-1", "tower-1": "tw-1", "system-1": "sys-x", "joint-1": "joint-1",
         "bearing-1": "brg-1", "soil-layer-1": "l1", "retaining-wall-1": "rw-1", "accelerogram-1": "rec-0"}
FIELD = {"new_supported_building_id": "bldg-steel-hall", "new_building_id": "bldg-steel-hall", "new_bridge_id": "br-2", "new_pier_id": "pier-2",
         "new_column_id": "col-st1", "new_beam_id": "beam-st1", "new_foundation_id": "fd-2", "new_foundation_a_id": "fd-3", "new_foundation_b_id": "fd-3",
         "new_governing_layer_id": "l2", "new_wall_storey_id": "s1"}
INSERT_NEW = {"InsertMember": "col-new", "InsertStorey": "s-new", "InsertSystem": "sys-new"}
out = []
for entry in entries:
    m = re.match(r"        En1998Mutation::(\w+)\(", entry)
    if not m:
        out.append(entry); continue
    variant = m.group(1)
    def sub(match):
        field, old = match.group(1), match.group(2)
        if field in FIELD:
            new = FIELD[field]
            if field == "new_storey_id":
                new = "s2"
            return f'{field}: String::from("{new}")'
        if field == "new_storey_id":
            return f'{field}: String::from("{"s3" if "Diaphragm" in variant else "s2"}")'
        if old == "variable-1":
            new = "br-q1" if "BridgeVariable" in variant else "tw-q1" if "TowerVariable" in variant else "s1-q"
        elif old == "tie-beam-1":
            new = "sl-1" if "SeismicSlope" in variant else "tb-1"
        elif old == "x" and variant in INSERT_NEW and field == "id":
            new = INSERT_NEW[variant]
        elif old in VALUE:
            new = VALUE[old]
        elif field == "id" and old == "sl-2" and variant == "InsertSoilLayer":
            new = "l8"
        elif field == "id" and old == "pier-2":
            new = "pier-3"
        elif field == "id" and old == "joint-2":
            new = "joint-4"
        elif old == "x" and field == "new_label":
            new = "Synthetic ground motion 4"
        elif old == "x" and field == "new_samples":
            new = "0 0.25 -0.5 1.0"
        else:
            return match.group(0)
        return f'{field}: String::from("{new}")'
    entry = re.sub(r'\b([a-z_0-9]+): String::from\("([^"]*)"\)', sub, entry)
    out.append(entry)
body = "".join(out)
head_fix = body
open(path, "w").write(head + "pub fn demo_mutation_cases() -> Vec<En1998Mutation> {" + body + "\n    ]\n}\n" + tail)

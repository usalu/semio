"""Zero test of DIN 4108. For every number of both examples and of their variants (the segments only in the demo) it lists the rows that do not stay open with the entry 0 although another value of the same entry makes them fail, and separately the rows that name the field. Rows of the oracle only: mould criterion, summer, moisture with a confirmed site, thermal bridges. Run from the subset folder `✳️any`; it only reads."""
import copy, importlib.util, json, pathlib, sys
sys.dont_write_bytecode = True
ANY = pathlib.Path.cwd()
spec = importlib.util.spec_from_file_location("oracle", ANY / "🔮️oracles/⚖️compliance/🐍️.py")
oracle = importlib.util.module_from_spec(spec); spec.loader.exec_module(oracle)
SWEEP = (0.001, 0.01, 0.1, 0.5, 0.8, 1.25, 2, 5, 20, 200)
VARIANTS = {"": {}, "humid": {"edits": [["rhInt", 0.55]]}, "large window": {"edits": [["zones[id=zone-living].windows[id=win-south].areaM2", 30]]},
            "segments": {"segments": [["bay", 0.85, 0.035, 10], ["stud", 0.15, 0.13, 50]]}}

def numbers(node, path=()):
    for key, value in node.items() if isinstance(node, dict) else enumerate(node) if isinstance(node, list) else ():
        if key == "cases": continue
        if isinstance(value, (int, float)) and not isinstance(value, bool): yield path + (key,), value
        else: yield from numbers(value, path + (key,))

def at(document, field, value):
    changed = copy.deepcopy(document); node = changed
    for key in field[:-1]: node = node[key]
    node[field[-1]] = value
    try: return oracle.forgotten_outcomes(changed)
    except (ZeroDivisionError, ValueError, OverflowError) as error: return type(error).__name__

count, outside, silent, named = 0, {}, {}, {}
for path in sorted(ANY.glob("🖼️assets/*/🔣️.json")):
    for variant, case in VARIANTS.items():
        if "segments" in case and path.parent.name != "🎬️demo": continue
        document = oracle.edited(json.loads(path.read_text(encoding="utf-8")), case)
        for field, value in numbers(document):
            count += 1
            zero = at(document, field, 0.0)
            if isinstance(zero, str):
                outside.setdefault(field[-1], zero); continue
            others = [rows for rows in (at(document, field, (value or 1.0) * factor) for factor in SWEEP) if not isinstance(rows, str)]
            for row, (status, fields) in zero.items():
                if fields and any(each.endswith("." + str(field[-1])) or each == field[-1] for each in fields): named.setdefault(field[-1], set()).add(row.split(".")[1])
                elif status in {"met", "notApplicable"} and any(rows[row][0] == "fail" for rows in others if row in rows):
                    silent.setdefault(field[-1], set()).add(f"{path.parent.name}/{variant or 'as committed'}: {row} {status}")
print("numbers", count)
print("named", {key: sorted(rows) for key, rows in sorted(named.items())})
print("outside the oracle", outside)
for key, rows in sorted(silent.items()): print("silent", key, sorted(rows))

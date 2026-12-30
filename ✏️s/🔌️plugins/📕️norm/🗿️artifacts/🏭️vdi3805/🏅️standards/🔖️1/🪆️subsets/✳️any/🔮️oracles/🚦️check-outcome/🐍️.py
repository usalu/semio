"""🚦️ Independent VDI 3805 document oracle: a committed snapshot (JSON on stdin or a path) to the status and utilisation of the size, authority and curve checks per heating valve, the Q-H curve checks and the power balance per pump, the extent of the referenced geometry, and the comparisons of the catalogue with itself (ids, identity records, record 210, links, curve units), `{"checks":[{"id","status","utilization"}]}`.

Written from the check descriptions in exact fractions; imports nothing from the Rust it judges. The least kvs per size and the 5 % band between the kvs value and its curve stand in the registry of normative values as unverified rows, and `--self-check` compares this table with them; the course a curve must take is the project's own rule. No source for any of them has been read, so such a check stays open with its utilisation, whether the entry meets the value or not. A negative kvs, stroke or flow fails, because no source could allow it. An entry of 0 that cannot be told from a forgotten one leaves its check open, unless the other entries already break the rule or the document states that the 0 is meant. Two missing entries never match each other.
"""

import importlib.util
import json
import pathlib
import sys
from fractions import Fraction

BAND = Fraction(1, 20)
SECONDS_PER_HOUR = 3600
#: ⚡️ The weight of one cubic metre of cold water in N: 1000 kg/m³ times 9.81 m/s².
WATER_WEIGHT_N_M3 = 9810
LEAST_KVS_M3_H = {10: "0.16", 15: "0.25", 20: "0.4", 25: "0.63", 32: "1", 40: "1.6", 50: "2.5", 65: "4", 80: "6.3", 100: "10", 125: "16", 150: "25", 200: "40", 250: "63", 300: "100"}

#: 🧢️ The utilisation of a demand without any capacity.
CAP = 10**6
#: 📏️ The words that make a geometry parameter a size, which cannot be 0.
SIZE_WORDS = ("length", "width", "height", "depth", "diameter", "radius", "thickness", "size", "länge", "laenge", "breite", "höhe", "hoehe", "tiefe", "durchmesser", "dicke")
#: 🗂️ The numbers of the sheets VDI 3805 counts, and those whose record 700 holds technical data instead of a title.
PUBLISHED_FROM_TO = range(1, 101)
TECHNICAL_700 = {2, 18, 20, 21, 22, 26, 27, 29}
#: 🔤️ The short keys of record 210 for each sheet, and the key of every typed attribute.
SHORT_KEYS = {(3, "qn"): "nominal_heat_output_w", (4, "q"): "nominal_flow_m3_s", (4, "h"): "nominal_head_m", (4, "p"): "motor_power_w", (4, "eta"): "hydraulic_efficiency", (6, "phi"): "standard_output_w", (6, "heat_exponent_n"): "n", (6, "l"): "length_m", (6, "h"): "height_m", (6, "d"): "depth_m"}
TYPED_KEYS = {
    "valveHeating": {"dn": "dn", "kvsM3S": "kvs", "pressureClass": "pressure_class", "connectionType": "connection_type", "authorityMin": "authority_min", "authorityMax": "authority_max"},
    "radiator": {"standardOutputW": "standard_output_w", "heatExponentN": "n", "lengthM": "length_m", "heightM": "height_m", "depthM": "depth_m", "connectionType": "connection_type"},
    "pumpHeating": {"dnSuction": "dn_suction", "dnDischarge": "dn_discharge", "nominalFlowM3S": "nominal_flow_m3_s", "nominalHeadM": "nominal_head_m", "motorPowerW": "motor_power_w", "hydraulicEfficiency": "hydraulic_efficiency"},
    "heatGenerator": {"nominalHeatOutputW": "nominal_heat_output_w", "fuelType": "fuel_type", "flowTempMaxC": "flow_temp_max_c", "returnTempMinC": "return_temp_min_c"},
}

#: 0️⃣ The entries of a catalogue whose 0 can be meant.
ZERO_PATHS = [{"template": template, "member": member, "used": True} for template, member in (("catalog.products[].configuration.attributes.authorityMin", None), ("curves[].points", "y"))]


def reference():
    """0️⃣ The independent reference of the stated zeros, shared by all norms."""
    path = next(parent / "⚖️compliance" / "0️⃣️stated-zeros" / "🐍️.py" for parent in pathlib.Path(__file__).resolve().parents if (parent / "⚖️compliance" / "0️⃣️stated-zeros").is_dir())
    spec = importlib.util.spec_from_file_location("norm_stated_zeros", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def exact(value):
    """🔢️ The decimal a document number is written as."""
    return Fraction(repr(value))


def row(check, holds, utilization):
    """🚦️ One outcome; a violated check never shows a utilisation below 1."""
    return {"id": check, "status": "pass" if holds else "fail", "utilization": float(utilization if holds else max(utilization, 1))}


def judged(check, holds, utilization, forgotten, sourced=True, impossible=False):
    """🕳️ One outcome that stays open when it holds only thanks to a forgotten entry, or when it is judged against a value without a read source and the entry is not impossible in itself."""
    if holds and forgotten:
        return {"id": check, "status": "unverifiedBasis", "utilization": 0.0}
    outcome = row(check, holds, utilization)
    return outcome if sourced or impossible else outcome | {"status": "unverifiedBasis"}


def judged_against_kvs(name, curve):
    """📈️ Whether a curve of a valve is its flow characteristic, by name or by units."""
    return "kvs" in name or (curve["xUnit"]["symbol"] == "%" and (curve["yUnit"]["symbol"] == "m3/h" or curve["yUnit"]["kind"] == "volume"))


def exact_points(curve):
    return [(exact(point["x"]), exact(point["y"])) for point in curve["points"]]


def forgotten_point(index, point, rests_at_zero, meant):
    """📍️ Whether an axis of a point may be forgotten: only the first point starts at x = 0, only a closed valve has y = 0 there, and `meant` says that the document states its zeros of y."""
    x, y = point
    if index == 0 and x == 0:
        return y == 0 and not rests_at_zero and not meant
    return x == 0 or (y == 0 and not meant)


def incomplete(points, rests_at_zero, meant):
    return len(points) < 2 or any(forgotten_point(index, point, rests_at_zero, meant) for index, point in enumerate(points))


def valve(product, curves, meant):
    """🚰️ The outcomes of one heating valve: the least kvs of its size (of the smallest size while the size is missing), its authority range, and the shape, the end and every point of its curves."""
    article, configuration = product["identity"]["articleNumber"], product["configuration"]
    attributes = configuration["attributes"]
    kvs, size = exact(attributes["kvsM3S"]) * SECONDS_PER_HOUR, attributes["dn"]
    least = Fraction(LEAST_KVS_M3_H[size or min(LEAST_KVS_M3_H)])
    yield judged(f"vdi3805.2.kvs.{article}", kvs >= least, least / kvs, size == 0, sourced=False, impossible=kvs < 0)
    low, high = exact(attributes["authorityMin"]), exact(attributes["authorityMax"])
    yield judged(f"vdi3805.2.authority.{article}", 0 <= low < high <= 1, 0, low == 0 and not meant(f"catalog.products[id={product['id']}].configuration.attributes.authorityMin"))
    for name in configuration["functionRefs"]:
        if name not in curves:
            continue
        points = exact_points(curves[name])
        rises = all(a[0] <= b[0] and a[1] <= b[1] for a, b in zip(points, points[1:]))
        yield judged(f"vdi3805.2.curve.{article}.{name}", rises, 0, incomplete(points, True, meant(f"curves[id={name}].points[0].y")), sourced=False)
        if not judged_against_kvs(name, curves[name]):
            continue
        end = max(flow for _, flow in points)
        margin = BAND * max(kvs, 1)
        yield judged(f"vdi3805.2.curve.kvsMatch.{article}.{name}", kvs >= 0 and abs(end - kvs) <= margin, end / (kvs + margin) if end > kvs + margin else (1 - BAND) * max(kvs, 0) / end, False, sourced=False, impossible=kvs < 0)
        ceiling = (1 + BAND) * kvs
        for index, (stroke, flow) in enumerate(points):
            yield judged(f"vdi3805.2.curve.point.{article}.{name}.{index}", stroke >= 0 and 0 <= flow <= ceiling, max(flow, 0) / ceiling, forgotten_point(index, (stroke, flow), True, meant(f"curves[id={name}].points[{index}].y")), sourced=False, impossible=stroke < 0 or flow < 0)


def power_balance(product):
    """⚡️ The motor power beside the power the water takes at the nominal flow and head: physics refutes a smaller motor, but a larger one proves nothing."""
    attributes = product["configuration"]["attributes"]
    flow, head, motor = (exact(attributes[name]) for name in ("nominalFlowM3S", "nominalHeadM", "motorPowerW"))
    check = f"vdi3805.4.hydraulicPower.{product['id']}"
    if flow <= 0 or head <= 0 or motor == 0:
        return judged(check, True, 0, True)
    taken = WATER_WEIGHT_N_M3 * flow * head
    return judged(check, taken <= motor, min(taken / motor, CAP) if motor > 0 else CAP, False, sourced=False, impossible=taken > motor)


def pump(product, curves, meant):
    """💧️ The outcomes of one pump: water never takes more power than the motor has, the head never rises with the flow, and no point is negative."""
    yield power_balance(product)
    article, name = product["identity"]["articleNumber"], product["configuration"]["attributes"].get("qhCurveRef") or next(iter(product["configuration"]["functionRefs"]), None)
    if name not in curves:
        return
    points = exact_points(curves[name])
    steps = [a[0] <= b[0] and a[1] >= b[1] for a, b in zip(points, points[1:])]
    yield judged(f"vdi3805.4.qh.{article}", all(steps), Fraction(len(points), sum(steps) + 1), incomplete(points, False, meant(f"curves[id={name}].points[0].y")), sourced=False)
    for index, (flow, head) in enumerate(points):
        yield judged(f"vdi3805.4.qh.point.{article}.{name}.{index}", flow >= 0 and head >= 0, 0, forgotten_point(index, (flow, head), False, meant(f"curves[id={name}].points[{index}].y")))


def extent(product, geometry):
    """🧊️ The outcomes of the referenced geometry: the bounding box holds every connection, and an axis without an extent is a missing maximum."""
    article, body = product["identity"]["articleNumber"], geometry.get(product["configuration"]["geometryRef"])
    if body is None:
        return
    sides = [(exact(body["bbox"]["min" + axis]), exact(body["bbox"]["max" + axis])) for axis in "XYZ"]
    held = all(low <= exact(at) <= high for connection in body["connections"] for at, (low, high) in zip(connection["position"], sides))
    volume = Fraction(1)
    for low, high in sides:
        volume *= high - low
    holds = held and all(low <= high for low, high in sides)
    flat = [low == high for low, high in sides]
    yield judged(f"vdi3805.1.geometry.bbox.{article}", holds, Fraction(1, 10**12) / volume if volume else 0, any(flat))
    unplaced = [connection["position"] == [0, 0, 0] for connection in body["connections"]]
    for number, connection in enumerate(body["connections"]):
        for axis, at, (low, high), missing in zip("xyz", map(exact, connection["position"]), sides, flat):
            yield judged(f"vdi3805.1.geometry.connection.position.{article}.{number}.{axis}", low <= at <= high, abs(at - low) / (high - low) if high != low else 0, missing or (unplaced[number] and sum(unplaced) > 1))
    for name, value in body["parameters"].items():
        yield judged(f"vdi3805.1.geometry.parameter.{article}.{name}", value >= 0, 0, value == 0 and (name == "scale" or any(size in name.lower() for size in SIZE_WORDS)))


def is_blank(text):
    return not (text or "").strip()


def in_a_circle(products):
    """🔁️ The products that a walk along their components reaches again."""
    parts = {product["id"]: {link["componentId"] for link in product["components"] if not is_blank(link["componentId"])} for product in products}

    def reaches_itself(start):
        seen, ahead = set(), list(parts[start])
        while ahead:
            here = ahead.pop()
            if here == start:
                return True
            if here not in seen:
                seen.add(here)
                ahead += parts.get(here, ())
        return False

    return {start for start in parts if reaches_itself(start)}


def as_number(text):
    try:
        return Fraction(text.strip().replace(",", "."))
    except (ValueError, AttributeError):
        return None


def same(one, other):
    return one.strip() == other.strip() or (as_number(one) is not None and as_number(one) == as_number(other))


def attribute_record(product):
    """🔁️ The comparison of the attributes with the records 210: fails on a different value or on two values for one key, and stays open for a value both sides lack or only the record holds."""
    article, sheet, attributes = product["id"], product["sheet"], product["configuration"]["attributes"]
    pairs = [(fields[at], fields[at + 1] if at + 1 < len(fields) else "") for record in product["records"] if record["family"] == "210" for fields in [record["fields"]] for at in range(1, len(fields), 2) if as_number(fields[at]) is None]
    held, twice = {}, set()
    for key, value in pairs:
        key = SHORT_KEYS.get((sheet, key.lower()), key.lower())
        if not is_blank(held.get(key)) and not is_blank(value) and not same(held[key], value):
            twice.add(key)
        held[key] = value
    if attributes["kind"] == "generic":
        entries = {entry["key"].lower(): entry["value"] for entry in attributes["entries"]}
        if not entries and not any(record["family"] == "210" for record in product["records"]):
            return {"id": f"vdi3805.{sheet}.sync.{article}", "status": "notApplicable", "utilization": 0.0}
        wrong = [key for key, value in entries.items() if held.get(key) != value]
        lacking = [key for key, value in entries.items() if is_blank(value)] + [key for key in held if key not in entries]
    else:
        typed = {key: attributes[name] for name, key in TYPED_KEYS[attributes["kind"]].items()}
        if "kvs" in typed:
            typed["kvs"] = float(typed["kvs"] * SECONDS_PER_HOUR)
        blank = {key for key, value in typed.items() if value in (0, "")}
        close = lambda key, value: abs(float(as_number(held.get(key, "")) or 0) - value) < 1e-9
        wrong = [key for key, value in typed.items() if (held.get(key, "") != value if isinstance(value, str) else not close(key, value))]
        if (attributes.get("qhCurveRef") or None) != held.get("qh_curve_ref"):
            wrong.append("qh_curve_ref")
        lacking = [key for key in blank if key != "authority_min" or is_blank(held.get(key))]
    faults = len(wrong) + len(twice)
    return judged(f"vdi3805.{sheet}.sync.{article}", not faults, faults, bool(lacking))


def identity(product):
    """🪪️ The outcome of the identity: six comparisons with record 100, its sheet and any second record 100 included."""
    named, records = product["identity"], [record["fields"] for record in product["records"] if record["family"] == "100"]
    at = lambda place: records[0][place] if records and len(records[0]) > place else ""
    expected = {1: named["manufacturerCode"], 2: named["productGroup"], 3: product["id"], 4: str(product["sheet"])}
    second = any(not is_blank(one) and not is_blank(other) and one.strip() != other.strip() for fields in records[1:] for one, other in zip(records[0][1:5], fields[1:5]))
    met = [product["id"] == named["articleNumber"], *(not is_blank(value) and at(place) == value for place, value in expected.items()), not second]
    contradicted = second or (not is_blank(named["articleNumber"]) and not met[0]) or any(not is_blank(value) and not is_blank(at(place)) and at(place) != value for place, value in expected.items())
    return judged(f"vdi3805.1.identity.{product['id']}", all(met), Fraction(len(met), sum(met)) if any(met) else CAP, False, sourced=all(met), impossible=contradicted)


def comparisons(product, products, curves, circular):
    """⚖️ The outcomes of one product that compare entries of the catalogue with each other."""
    article, sheet, known = product["id"], product["sheet"], {other["id"] for other in products if not is_blank(other["id"])}
    yield identity(product)
    if sheet not in PUBLISHED_FROM_TO:
        yield row(f"vdi3805.{sheet}.reserved.{article}", False, 1)
    yield attribute_record(product)
    for place, record in enumerate(product["records"]):
        yield judged(f"vdi3805.1.records.family.{article}.{place}", record["fields"][:1] == [record["family"]], 0, is_blank(record["family"]))
        if sheet == 23 and record["family"] == "110":
            yield row(f"vdi3805.23.record.110.{article}.{place}", (as_number(record["fields"][1]) or 0) > 10, 0)
    for list_name, link in (("accessories", "accessoryId"), ("components", "componentId")):
        targets = [held[link] for held in product[list_name]]
        faults = sum(target not in known or target == article for target in targets)
        faults += list_name == "components" and article in circular and article not in targets
        yield row(f"vdi3805.1.{list_name}.{article}", not faults, Fraction(len(targets), len(targets) - faults) if len(targets) > faults else CAP if faults else 0)
    titles = [record["fields"] for record in product["records"] if record["family"] == "700"]
    if titles and sheet not in TECHNICAL_700:
        for language, place in (("de", 2), ("en", 4)):
            wanted = next((title["text"] for title in product["title"] if title["locale"] == language), "")
            holds = not is_blank(wanted) and all(len(fields) > place and fields[place] == wanted for fields in titles)
            yield row(f"vdi3805.1.title.700.{article}.{language}", holds, 1 if holds else CAP)
    attributes = product["configuration"]["attributes"]
    if sheet == 4:
        name, exists = attributes.get("qhCurveRef"), attributes.get("qhCurveRef") in curves
        yield judged(f"vdi3805.4.qhCurveRef.{article}", exists, 1 if exists else CAP, False, sourced=not is_blank(name))
    judged_units = [(f"vdi3805.2.curve.units.{article}.{name}", name, {"%": (True, Fraction(1, 100))}, {"m3/h": (False, Fraction(1, SECONDS_PER_HOUR))}) for name in product["configuration"]["functionRefs"] if sheet == 2 and name in curves and judged_against_kvs(name, curves[name])]
    for check, name, *admitted in judged_units:
        met, wrong_factor = 0, False
        for unit, choices in zip((curves[name]["xUnit"], curves[name]["yUnit"]), admitted):
            difference, factor = choices.get(unit["symbol"], (next(iter(choices.values()))))
            departs = unit["symbol"] in choices and abs(exact(unit["siFactor"]) / factor - 1) > Fraction(1, 10**6)
            met += (unit["symbol"] in choices) + (unit["delta"] == difference) + (unit["siFactor"] > 0 and not departs)
            wrong_factor |= departs
        yield judged(check, met == 6, Fraction(6, met) if met else CAP, False, sourced=False, impossible=wrong_factor)


def catalogue(products, curves):
    """📚️ The outcomes of the unique ids and of every product; a product no path can name by its id marks its rows with its place."""
    ids = [product["id"] for product in products]
    if ids:
        yield judged("vdi3805.1.products.uniqueId", len(set(ids)) == len(ids), Fraction(len(ids), len(set(ids))), any(map(is_blank, ids)))
    circular = in_a_circle(products)
    for place, product in enumerate(products, 1):
        mark = f"@{place}" if ids.count(product["id"]) > 1 or not product["id"] or set(product["id"]) & set(".]=") else ""
        for outcome in comparisons(product, products, curves, circular):
            yield outcome | {"id": outcome["id"] + mark}


def evaluate(document):
    """📋️ The outcomes of the contradicted statements, of the catalogue compared with itself, and of every heating valve, pump and referenced geometry."""
    judges = {"valveHeating": valve, "pumpHeating": pump}
    statements, checks, meant = document.get("statedZeros", []), [], lambda path: False
    if statements:
        zeros = reference()
        meant = lambda path: zeros.basis(statements, ZERO_PATHS, path, document)["basis"] == "stated"
        checks += [{"id": f"vdi3805.1.statedZero.{index + 1}", "status": "fail", "utilization": 1.0} for index, _ in zeros.faults(statements, ZERO_PATHS, document)]
    checks += catalogue(document["catalog"]["products"], document["curves"])
    for product in document["catalog"]["products"]:
        judge = judges.get(product["configuration"]["attributes"]["kind"])
        checks += [*(judge(product, document["curves"], meant) if judge else ()), *extent(product, document["geometry"])]
    return {"checks": checks}


def self_check():
    """📇️ The tables of this oracle beside the registry rows the program reads."""
    registry = next(parent / "⚖️compliance/📜️annex-and-tables/🔖️ndp/🔣️.json" for parent in pathlib.Path(__file__).resolve().parents if (parent / "⚖️compliance/📜️annex-and-tables/🔖️ndp/🔣️.json").is_file())
    rows = {entry["id"]: entry for entry in json.loads(registry.read_text(encoding="utf8"))["entries"] if entry["id"].startswith("ndp.vdi3805-2.")}
    own = {f"ndp.vdi3805-2.kvs-min.dn{size}": Fraction(least) for size, least in LEAST_KVS_M3_H.items()} | {"ndp.vdi3805-2.kvs-curve-tolerance": BAND}
    assert rows.keys() == own.keys(), rows.keys() ^ own.keys()
    for name, value in own.items():
        assert exact(rows[name]["recommended"]) == exact(rows[name]["naDe"]) == value, name


if __name__ == "__main__":
    if "--self-check" in sys.argv:
        sys.exit(self_check())
    paths = [argument for argument in sys.argv[1:] if not argument.startswith("--")]
    print(json.dumps(evaluate(json.load(open(paths[0], encoding="utf8") if paths else sys.stdin))))

"""🔮️ Time-travel witness oracle: every pinned row exists in its norm and shows the witnessed utilisation before and after the edit, judged by the norms' own Python oracles on the example document. Prints `{"rows":[...]}`; `problems` names what drifted."""

import copy
import glob
import importlib.util
import json
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
NORMS = os.path.normpath(os.path.join(HERE, "..", "..", "..", "🗿️artifacts"))
SUBSET = os.path.join("🏅️standards", "🔖️1", "🪆️subsets", "✳️any")
DEFAULT = os.path.join("🎬️scene", "🧪️tests", "🧫️fixtures", "📄️documents", "📍️default", "🔣️.json")
JSON_DOCUMENTS = {
    "en1993": os.path.join("🖼️assets", "✅️heb240-compliant", "snapshot.json"),
    "en1999": os.path.join("🖼️assets", "🏠️aluminium-roof-purlin", "🏠️aluminium-roof-purlin", "🔣️.json"),
    "din4108": os.path.join("🖼️assets", "🎬️failing-thin-insulation", "🔣️.json"),
    "iso16757": os.path.join("🧪️tests", "🧫️fixtures", "🕳️forgotten-entries", "📄️document.json"),
    **{variant: DEFAULT for variant in ("en1994", "en1995", "en1996", "en1997", "en1998", "din18599")},
}
TOKEN = re.compile(r'"(?:\\.|[^"\\])*"|[{}\[\]=]|[^\s{}\[\]="]+')


def camel(name):
    head, *rest = name.split("-")
    return head + "".join(part[:1].upper() + part[1:] for part in rest)


def pascal(name):
    return name.upper() if re.fullmatch(r"rc\d|n", name) else "".join(part[:1].upper() + part[1:] for part in name.split("-"))


def scalar(token, kind):
    if token == "_":
        return None
    if token.startswith('"'):
        return json.loads(token)
    if token in ("true", "false"):
        return token == "true"
    number = None if kind in ("TEXT", "ENUM") else re.fullmatch(r"(-?\d+(?:\.\d+)?(?:e-?\d+)?)[A-Za-z/%*]*\d?", token)
    if number is None:
        return token
    return float(number[1]) if "." in number[1] or "e" in number[1] else int(number[1])


def value(tokens, at, enum, kind=None, key=""):
    if tokens[at] == "{":
        record, at = {}, at + 1
        while tokens[at] != "}":
            name = camel(tokens[at])
            record[name], at = value(tokens, at + 2, enum, key=name)
        return record, at + 1
    if tokens[at] == "[":
        items, at = [], at + 1
        while tokens[at] != "]":
            item, at = value(tokens, at, enum)
            items.append(item)
        return items, at + 1
    found = scalar(tokens[at], kind)
    return enum(found) if isinstance(found, str) and (kind == "ENUM" or key in ("slabSystem", "position", "bondCondition", "kind", "category", "source", "rating")) else found, at + 1


def dsl(path, enum, enum_headers):
    """🗣️ The flat-table subset of a norm example DSL as a snapshot document."""
    document, table, columns = {}, None, []
    for line in open(path, encoding="utf-8").read().split("\n")[1:]:
        head = re.fullmatch(r"([\w-]+) \[(.*)\] \{", line)
        if table is None and head:
            table, columns = camel(head[1]), [(camel(column.split(":")[0]), column.split(":")[1]) for column in head[2].split()]
            document[table] = []
        elif table is not None and line == "}":
            table = None
        elif table is not None:
            tokens, at, row = TOKEN.findall(line), 0, {}
            for name, kind in columns:
                row[name], at = value(tokens, at, enum, kind, name)
            document[table].append(row)
        else:
            for name, text in re.findall(r'([\w-]+)=("(?:\\.|[^"\\])*"|\S+)', line):
                found = scalar(text, None)
                document[camel(name)] = enum(found) if camel(name) in enum_headers else found
    return document


def module(variant_root, oracle):
    path = os.path.join(variant_root, "🔮️oracles", oracle, "🐍️.py")
    sys.path.insert(0, os.path.dirname(path))
    spec = importlib.util.spec_from_file_location(f"oracle_{len(sys.modules)}", path)
    loaded = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = loaded
    spec.loader.exec_module(loaded)
    return loaded


def document(variant, root, example, path):
    if variant in JSON_DOCUMENTS:
        return json.load(open(os.path.join(root, JSON_DOCUMENTS[variant]), encoding="utf-8"))
    if variant == "vdi3805":
        product = re.search(r"products\[id=([^\]]+)\]", path)[1]
        line = next(line for line in open(source(root, example), encoding="utf-8").read().split("id=cfg.")[1:] if line.startswith(product))
        return {"catalog": {"products": [{"id": product, "configuration": {"attributes": {"heatExponentN": float(re.search(r"heatExponentN=([\d.]+)", line)[1])}}}]}}
    enum, headers = {"en1990": (camel, ("structureKind",)), "en1992": (pascal, ("annex", "cementType", "reliabilityClass"))}.get(variant, (str, ()))
    return dsl(source(root, example), enum, headers)


def source(root, example):
    return min(glob.glob(os.path.join(root, "🖼️assets", "*" + example, "**", "*.dsl.semio"), recursive=True), key=len)


def field(snapshot, path, update=None):
    parts = re.findall(r"(\w+)(?:\[id=([^\]]+)\])?", path)
    current = snapshot
    for index, (key, identifier) in enumerate(parts):
        if index == len(parts) - 1:
            if update is not None:
                current[key] = update
            return current[key]
        current = current[key]
        if identifier:
            current = next(item for item in current if item["id"] == identifier)


def judged(rows):
    if isinstance(rows, dict) and "checks" in rows:
        rows = rows["checks"]
    if isinstance(rows, list):
        return {row["id"]: None if row.get("status") in ("info", "notApplicable") else row.get("utilization") for row in rows}
    return rows


def en1994(root):
    oracle = module(root, "🚦️check-outcome")

    def rows(snapshot):
        beam = snapshot["beams"][0]
        steel = oracle.Steel(beam["steel"], beam["slabThicknessM"])
        hc = max(beam["slabThicknessM"] - beam["sheeting"]["heightM"], 0.04)
        width = 2 * min(beam["spanM"] / 8, beam["spacingM"] / 2)
        axis, _ = oracle.transformed(steel, beam["slabThicknessM"], width, hc, oracle.E_A / beam["concreteECmPa"])
        k_c = min(1 / (1 + hc / (2 * max(axis - hc / 2, 1e-3))) + 0.3, 1.0)
        minimum = 0.9 * k_c * 0.8 * oracle.fctm(beam["concreteFCkPa"]) * hc / oracle.REBAR_FSK
        assert beam["support"] == "simplySupported"
        return {f"en1994.7.4.crack.{beam['id']}": max(minimum / beam["asHoggingM2PerM"], beam["barSpacingM"] / 0.3)}

    return rows


def din4108(root):
    oracle = module(root, "⚖️compliance")

    def rows(snapshot):
        assert not snapshot["bb2DetailsConform"] and oracle.bridge_outcome(snapshot)[0] in ("met", "unverifiedBasis", "fail")
        opaque = sum(element["areaM2"] for element in snapshot["elements"] if element["kind"] not in ("window", "door"))
        return {"din4108-bb2.delta-u": sum(bridge["psi"] * bridge["lengthM"] for bridge in snapshot["thermalBridges"]) / opaque / 0.10}

    return rows


def evaluator(variant, root):
    if variant == "en1994":
        return en1994(root)
    if variant == "din4108":
        return din4108(root)
    if variant == "en1996":
        return lambda snapshot: {f"en1996.2.bedjoint.{wall['id']}": max(wall["bedJointThicknessM"] / 0.015, 0.006 / wall["bedJointThicknessM"]) for wall in snapshot["walls"]}
    if variant == "din16798":
        return lambda snapshot: {f"din16798-1.noise.{zone['id']}": zone["noiseDb"] / 35 for zone in snapshot["zones"]}
    if variant == "vdi3805":
        ceiling = module(root, "⚖️compliance").RADIATOR_N_MAX
        return lambda snapshot: {f"vdi3805.6.n.{product['id']}": product["configuration"]["attributes"]["heatExponentN"] / ceiling for product in snapshot["catalog"]["products"]}
    if variant == "din18599":
        oracle = module(root, "⚖️compliance")
        return lambda snapshot: {check: float(computed / limit) for check, (computed, limit) in oracle.expectations(snapshot).items()}
    oracle = module(root, "🚦️check-outcome")
    return lambda snapshot: judged(oracle.evaluate(snapshot))


def declared(root, check):
    """🏷️ Whether a Rust check source builds this row id."""
    for path in glob.glob(os.path.join(root, "🧬️schema", "**", "*.rs"), recursive=True):
        if os.sep + "🧪️tests" + os.sep in path:
            continue
        for literal in re.findall(r'"((?:en|din|iso|vdi)\d[\w.\-{}:]*)"', open(path, encoding="utf-8").read()):
            pattern = "[^.]+".join(re.escape(part) for part in re.split(r"\{[^}]*\}", literal))
            if literal.count(".") >= 2 and re.fullmatch(pattern, check):
                return True
            if literal == check:
                return True
    return False


def judge(artifact):
    variant, pin = artifact["variant"], artifact["pin"]
    root = os.path.join(NORMS, next(name for name in os.listdir(NORMS) if name.endswith(variant)), SUBSET)
    path, check = pin["field"]["path"], pin["check"]
    snapshot, rows = document(variant, root, artifact["example"], path), evaluator(variant, root)
    problems = [] if declared(root, check) else [f"{variant}: no check source builds {check}"]
    for name, state in pin["states"].items():
        edited = copy.deepcopy(snapshot)
        if name == "before" and field(edited, path) != state["value"]:
            problems.append(f"{variant}: the example holds {field(edited, path)} at {path}, not {state['value']}")
        field(edited, path, state["value"])
        found = rows(edited)
        key = check if check in found else "en1993.7.sls" if variant == "en1993" else check
        if key not in found:
            problems.append(f"{variant}: the oracle reports no row {check} {name} the edit")
        elif (found[key] is None) != (state["utilization"] is None) or (found[key] is not None and abs(found[key] - state["utilization"]) > 5e-5):
            problems.append(f"{variant}: {check} {name} the edit is {found[key]}, not {state['utilization']}")
    return {"variant": variant, "check": check, "problems": problems}


if __name__ == "__main__":
    sys.dont_write_bytecode = True
    witness = json.load(open(sys.argv[1] if len(sys.argv) > 1 else os.path.join(HERE, "..", "🧫️witness", "🔣️.json"), encoding="utf-8"))
    print(json.dumps({"rows": [judge(artifact) for artifact in witness["artifacts"] if artifact["pin"]]}))

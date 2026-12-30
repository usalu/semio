"""🏷️ Independent VDI 3805 reading of the example texts: a `-fail` or `nonconforming` text breaks at least one of the conditions below, every other text breaks none.

Reads the record rows of the DSL text only and imports nothing from the Rust it judges. The numeric ranges are those of this project, not verified against the printed sheets.
"""

import pathlib
import re
import shlex
import sys

ASSETS = next(parent for parent in pathlib.Path(__file__).resolve().parents if parent.name.endswith("any")) / "🖼️assets"
RECORD = re.compile(r'\{family="?([0-9.]+)"? fields=\[([^\]]*)\]')
DIAMETERS = {10, 15, 20, 25, 32, 40, 50, 65, 80, 100, 125, 150, 200, 250, 300}


def limits(sheet, value):
    """📏️ The conditions of one sheet on the attributes of its record 210."""
    number = lambda key: float(value.get(key) or 0)
    if sheet == 2:
        yield "dn", number("dn") in DIAMETERS
        yield "pressure class", bool(value.get("pressure_class"))
        yield "authority", 0 <= number("authority_min") < number("authority_max") <= 1
    if sheet == 3:
        yield "heat output", number("nominal_heat_output_w") >= 1
        yield "fuel", bool(value.get("fuel_type"))
        yield "return temperature", 5 <= number("return_temp_min_c") < number("flow_temp_max_c")
    if sheet == 4:
        yield "flow", number("nominal_flow_m3_s") >= 1e-6
        yield "efficiency", 0 < number("hydraulic_efficiency") <= 1
    if sheet == 6:
        yield "output", number("standard_output_w") >= 1
        yield "exponent", 1.1 <= number("n") <= 1.5
        yield "connection", bool(value.get("connection_type"))


def broken(text):
    """🚫️ The conditions a text breaks: the declared record count, record 100 of every product and the attribute limits of its sheet."""
    records = [(family, shlex.split(fields)) for family, fields in RECORD.findall(text)]
    found = [] if int(re.search(r"record-count=(\d+)", text)[1]) == len(records) else ["record count"]
    products = [row for row in re.split(r"(?=\{manufacturer-code=)", text)[1:]]
    for row in products:
        held = [(family, shlex.split(fields)) for family, fields in RECORD.findall(row)]
        identity = next((fields for family, fields in held if family == "100"), None)
        if identity is None:
            found.append("record 100")
            continue
        for fields in (fields for family, fields in held if family == "210"):
            found += [name for name, holds in limits(int(identity[4]), dict(zip(fields[1::2], fields[2::2]))) if not holds]
    return found


if __name__ == "__main__":
    wrong = 0
    texts = sorted(ASSETS.glob("*/*dsl.semio"))
    for path in texts:
        name = re.sub(r"^[^a-z]+", "", path.parent.name)
        found = broken(path.read_text(encoding="utf-8"))
        kept = bool(found) == (name.endswith("-fail") or name == "nonconforming")
        wrong += not kept
        print("ok  " if kept else "FAIL", name, found)
    print(len(texts), "examples,", wrong, "wrong")
    sys.exit(bool(wrong or not texts))

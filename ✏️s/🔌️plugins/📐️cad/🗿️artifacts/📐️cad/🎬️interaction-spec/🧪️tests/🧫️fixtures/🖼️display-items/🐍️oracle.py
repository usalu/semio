"""🐍️ Independent oracle: recomputes visibility, values and native texts of every display item with `math`, `cmath` and `decimal`."""
import cmath
import decimal
import json
import math
import operator
import pathlib
import re

UNITS = {"length": (2, " m"), "angle": (1, "°"), "area": (2, " m²"), "volume": (2, " m³"), "count": (0, ""), "slope": (1, " %"), "ratio": (2, ""), "energy": (0, " kWh"), "plain": (2, "")}
FACTORS = {"angle": 180 / math.pi, "slope": 100}
TONES = {"neutral", "good", "warning", "error"}


class Hidden(Exception):
    pass


def evaluate(expr, context):
    if expr["kind"] == "const":
        return expr["value"]
    if expr["kind"] == "path":
        current = context
        for segment in expr["segments"]:
            current = current.get(segment["name"]) if current is not None else None
        return current
    if expr["kind"] == "binop":
        return {"<": operator.lt}[expr["operation"]](evaluate(expr["left"], context), evaluate(expr["right"], context))
    raise KeyError(expr["kind"])


def present(value):
    if value is None:
        raise Hidden
    return value


def written(value, quantity, precision, language):
    if isinstance(value, bool):
        return "✓" if value else "✗"
    digits, unit = UNITS[quantity]
    digits = digits if precision is None else precision
    exact = decimal.Decimal(float(value * FACTORS.get(quantity, 1)))
    rounded = exact.quantize(decimal.Decimal(1).scaleb(-digits), rounding=decimal.ROUND_HALF_EVEN)
    text = str(abs(rounded) if rounded == 0 else rounded)
    return (text.replace(".", ",") if language == "de" else text) + unit


def both(value, quantity, precision=None):
    return {language: written(value, quantity, precision, language) for language in ("en", "de")}


def arm(center, point):
    d = [b - a for a, b in zip(center, point)]
    length = math.hypot(*d)
    if length <= 1e-9:
        raise Hidden
    return [x / length for x in d]


def resolve(item, context):
    def get(name):
        return present(evaluate(item[name], context))

    kind, out = item["kind"], {}
    tone = evaluate(item["tone"], context) if "tone" in item else None
    out["tone"] = tone if tone in TONES else None
    if kind == "label":
        get("position")
        values = {name: (present(evaluate(v["value"], context)), v["quantity"], v.get("precision")) for name, v in item.get("values", {}).items()}
        out["text"] = {language: re.sub(r"\{(\w+)\}", lambda m: written(*values[m[1]], language), item["text"]["native"][language]) for language in ("en", "de")}
    elif kind == "dimension":
        start, end = get("from"), get("to")
        out["offset"] = get("offset")
        out["value"] = get("value") if "value" in item else math.dist(start, end)
        out["text"] = both(out["value"], item["quantity"], item.get("precision"))
    elif kind == "angle":
        center = get("center")
        if "sweep" in item:
            start, sweep = get("from"), get("sweep")
            arm(center, start)
            if abs(sweep) > math.tau + 1e-9:
                raise Hidden
            turned = complex(start[0] - center[0], start[1] - center[1]) * cmath.exp(1j * sweep)
            out.update(value=sweep, sweep=sweep, to=[center[0] + turned.real, center[1] + turned.imag, start[2]], text=both(abs(sweep), "angle"))
        else:
            a, b = arm(center, get("from")), arm(center, get("to"))
            out["value"] = 2 * math.asin(min(1.0, math.dist(a, b) / 2))
            out["text"] = both(out["value"], "angle")
    elif kind == "polyline":
        points = get("points")
        if len(points) < 2 or any(p is None for p in points):
            raise Hidden
        out.update(points=points, closed=item["closed"], filled=item["filled"])
    elif kind == "parts":
        parts = get("parts")
        if not parts or any(min(p["extent"]) <= 1e-6 for p in parts):
            raise Hidden
        out["parts"] = [{"yaw": 0, **p} for p in parts]
    elif kind == "readout":
        rows = []
        for row in item["rows"]:
            value = evaluate(row["value"], context)
            if value is None:
                continue
            resolved = {"id": row["id"], "value": value, "text": both(value, row["quantity"], row.get("precision"))}
            if "tone" in row:
                resolved["tone"] = evaluate(row["tone"], context)
            rows.append(resolved)
        if not rows:
            raise Hidden
        out["rows"] = rows
    elif kind == "snap":
        out["position"], out["snapKind"] = get("position"), get("snapKind")
        if out["snapKind"] == "none":
            raise Hidden
    elif kind == "markers":
        rows = [r for r in get("items") if r["position"] is not None and r["value"] is not None]
        if not rows:
            raise Hidden
        out["items"] = [{**r, "text": both(r["value"], "count" if float(r["value"]).is_integer() else "plain")} for r in rows]
    elif kind == "entity-highlight":
        found = get("entityId")
        out["entityId"] = found if isinstance(found, str) else [i for i in found if i]
        if not out["entityId"]:
            raise Hidden
    elif kind == "point":
        out["position"] = get("position")
    elif kind == "segment":
        out["from"], out["to"] = get("from"), get("to")
    else:
        raise KeyError(kind)
    return out


def close(a, b, tolerance):
    if isinstance(a, dict):
        return isinstance(b, dict) and all(close(v, b.get(k), tolerance) for k, v in a.items())
    if isinstance(a, list):
        return isinstance(b, list) and len(a) == len(b) and all(close(x, y, tolerance) for x, y in zip(a, b))
    if isinstance(a, (int, float)) and not isinstance(a, bool):
        return isinstance(b, (int, float)) and math.isclose(a, b, rel_tol=tolerance, abs_tol=tolerance)
    return a == b


def main():
    fixture = json.loads((pathlib.Path(__file__).parent / "🔣️.json").read_text(encoding="utf8"))
    for case in fixture["cases"]:
        try:
            got = {"visible": True, **resolve(case["item"], case.get("context", {}))}
        except Hidden:
            got = {"visible": False}
        assert close(case["expect"], got, fixture["tolerance"]), (case["name"], got)
    print(f"{len(fixture['cases'])} cases agree")


if __name__ == "__main__":
    main()

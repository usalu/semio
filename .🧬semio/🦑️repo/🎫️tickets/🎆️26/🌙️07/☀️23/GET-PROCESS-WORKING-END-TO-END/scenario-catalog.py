import json, math
from pathlib import Path
_PROCESS = Path(__file__).resolve().parents[7] / "✏️s/🔌️plugins/🏭️process"
_EXT = _PROCESS / "🧩️extensions"
EXT_DIRS = {"metal": "🔩️metal", "wood": "🪵️wood", "robotic": "🤖️robotic", "concrete": "🧱️concrete"}
EDGE_FRACTION = 0.25
SIDES = [0.01, 0.02, 0.03, 0.04, 0.05, 0.06, 0.08, 0.1, 0.15, 0.2, 0.3, 0.4, 0.6, 0.8, 1.2, 1.6]
HEIGHTS = [0.002, 0.003, 0.004, 0.006, 0.01, 0.015, 0.018, 0.02, 0.03, 0.04, 0.055, 0.06, 0.08, 0.1, 0.15, 0.2, 0.3, 0.4, 0.6]
GENERIC = {"Generic Saw": (0.15, 0.15, 0.06, "cut"), "Generic Drill": (0.15, 0.15, 0.06, "drill"), "Generic Attacher": (0.15, 0.15, 0.06, "attach")}


def load(ext):
    payload = json.loads((_EXT / EXT_DIRS[ext] / "🧩️component/🔣️.json").read_bytes())["manifest"]["topicContributions"][0]["payload"]
    return payload["label"]["en"], json.loads(payload["machinesJson"])


def section_label(ext):
    return load(ext)[0]


def en(text):
    return text["en"] if isinstance(text, dict) else text


def tool_extent(capability):
    recipe = capability["recipe"]
    value = {p["id"]: p["value"] for p in capability["parameters"]}
    kind = recipe["recipe"]
    get = lambda key: value[recipe[key]]
    if kind == "discCut":
        return (get("diameter"), get("diameter"), get("kerf"), math.pi / 4)
    if kind == "bladeCut":
        return (get("kerf"), get("length"), get("depth"), 1.0)
    if kind == "pocketCut":
        return (get("diameter"), get("diameter"), get("depth"), 1.0)
    if kind == "slotCut":
        return (get("width"), get("length"), get("depth"), 1.0)
    if kind == "sphereCut":
        return (2 * get("radius"), 2 * get("radius"), 2 * get("radius"), math.pi / 6)
    if kind == "boreDrill":
        return (2 * get("radius"), 2 * get("radius"), get("depth"), math.pi / 4)
    if kind == "cylinderAttach":
        return (2 * get("radius"), 2 * get("radius"), get("length"), math.pi / 4)
    if kind == "sphereAttach":
        return (2 * get("radius"), 2 * get("radius"), 2 * get("radius"), math.pi / 6)
    return (get("width"), get("depth"), get("height"), 1.0)


def operand(op, capability, stock, edge):
    kind = op["operand"]
    if kind == "stock":
        w, d, h = stock
        return {"width": w, "depth": d, "height": h, "maxDimension": max(w, d, h), "minDimension": min(w, d, h)}[op["quantity"]]
    if kind == "parameter":
        return next(p["value"] for p in capability["parameters"] if p["id"] == op["id"])
    if kind == "placement":
        return edge
    return op["value"]


def verdict(capability, stock):
    edge = EDGE_FRACTION * min(stock[0], stock[1])
    errors, warnings = 0, 0
    for rule in capability["rules"]:
        left, right = operand(rule["left"], capability, stock, edge), operand(rule["right"], capability, stock, edge)
        passed = left >= rule["factor"] * right + rule["margin"] if rule["comparison"] == "atLeast" else left <= rule["factor"] * right - rule["margin"]
        if not passed:
            errors, warnings = (errors + 1, warnings) if rule["severity"] == "error" else (errors, warnings + 1)
    return errors, warnings


VISIBLE_BELOW = 5e-5
VISIBLE_ABSOLUTE = 3e-4
VISIBLE_RELATIVE = 5e-4


def visible(delta, volume):
    return delta / volume >= VISIBLE_RELATIVE if volume < VISIBLE_BELOW else delta >= VISIBLE_ABSOLUTE


def classify(capability, stock):
    kind = capability["recipe"]["recipe"]
    ex, ey, ez, shape = tool_extent(capability)
    w, d, h = stock
    volume = w * d * h
    if kind.endswith("Attach"):
        if ez >= 1.4 * h or ex >= 1.4 * w or ey >= 1.4 * d:
            added = tool_volume(capability) * max(0.0, min(0.5, 1 - h / ez))
            return ("attach", 0) if visible(added, volume) else ("attach~", 5)
        if ex <= 0.8 * w and ey <= 0.8 * d and ez <= 0.9 * h:
            return "embed", 1
        return None, 9
    if not (w >= 1.3 * ex or d >= 1.3 * ey or h >= 1.3 * ez):
        return None, 9
    removed = min(ex, w) * min(ey, d) * min(ez, h) * shape
    base = "drill" if kind == "boreDrill" else "cut"
    return (base, 0) if visible(removed, volume) else (base + "~", 5)


def plan(capability):
    best = None
    for side in SIDES:
        for height in HEIGHTS:
            stock = (side, side, height)
            errors, warnings = verdict(capability, stock)
            kind, rank = classify(capability, stock)
            if errors or kind is None:
                continue
            key = (rank // 5, warnings, rank, side * side * height)
            if best is None or key < best[0]:
                best = (key, stock, kind)
    return None if best is None else (best[1], best[2], best[0][1])


def parameter_only_errors(capability):
    return [rule["id"] for rule in capability["rules"] if rule["severity"] == "error" and "stock" not in (rule["left"]["operand"], rule["right"]["operand"]) and "placement" not in (rule["left"]["operand"], rule["right"]["operand"]) and not _holds(rule, capability)]


def _holds(rule, capability):
    left, right = operand(rule["left"], capability, (1, 1, 1), 0), operand(rule["right"], capability, (1, 1, 1), 0)
    return left >= rule["factor"] * right + rule["margin"] if rule["comparison"] == "atLeast" else left <= rule["factor"] * right - rule["margin"]


def duration_text(seconds):
    whole = int(max(seconds, 0) + 0.5)
    if whole < 60:
        return "≈ %d s" % whole
    if whole < 3600:
        return "≈ %d min %d s" % (whole // 60, whole % 60)
    return "≈ %d h %d min" % (whole // 3600, whole % 3600 // 60)


def trimmed(value):
    text = ("%.1f" % value)
    return text.rstrip("0").rstrip(".") if "." in text else text


def tool_summary(capability):
    recipe = capability["recipe"]["recipe"]
    ex, ey, ez, _ = tool_extent(capability)
    mm = lambda metres: trimmed(metres * 1000.0)
    if recipe in ("discCut", "cylinderAttach"):
        return "Ø %s × %s mm" % (mm(ex), mm(ez))
    if recipe in ("sphereCut", "sphereAttach"):
        return "Ø %s mm" % mm(ex)
    if recipe == "boreDrill":
        return "Ø %s mm, Depth %s mm" % (mm(ex), mm(ez))
    return "%s × %s × %s mm" % (mm(ex), mm(ey), mm(ez))


def tool_volume(capability):
    ex, ey, ez, shape = tool_extent(capability)
    recipe = capability["recipe"]["recipe"]
    return {"discCut": math.pi * (ex / 2) ** 2 * ez, "cylinderAttach": math.pi * (ex / 2) ** 2 * ez, "boreDrill": math.pi * (ex / 2) ** 2 * ez, "sphereCut": 4 / 3 * math.pi * (ex / 2) ** 3, "sphereAttach": 4 / 3 * math.pi * (ex / 2) ** 3}.get(recipe, ex * ey * ez)


def duration_seconds(capability):
    return capability["duration"]["setupSeconds"] + capability["duration"]["secondsPerCubicMeter"] * tool_volume(capability)


def mm_text(metres):
    return "%.0fmm" % (metres * 1000.0)

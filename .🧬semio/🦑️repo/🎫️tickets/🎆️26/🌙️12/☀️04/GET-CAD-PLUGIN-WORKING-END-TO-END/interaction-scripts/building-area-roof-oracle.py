"""📐️ Checks the committed shed and gable roofs against closed-form ridge and eave levels, surface area and volume."""
import importlib.util, json, math, pathlib, sys

ticket = pathlib.Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location("simulator", ticket / "simulate-interaction.py")
sim = importlib.util.module_from_spec(spec)
spec.loader.exec_module(sim)
[asset] = ticket.parents[6].glob("✏️s/🔌️plugins/📐️cad/**/🏗️modelDefinitions/🏢️aec.building/🕹️interactions/*placeRoof.json")
roof = json.loads(asset.read_text())
down = lambda x, y, z=0: ("pointer.down", {"point": [x, y, z]})
typed = lambda field, value: (f"set.{field}", {"value": value})
failures = 0
for form, mode, length, width, overhang, eave, pitch in (("gable", "form.gable", 10, 6, 0.5, 3.2, 43), ("gable", "form.gable", 7, 9, 0.0, 2.8, 30), ("shed", "form.shed", 8, 5, 0.4, 3.5, 12)):
    session = sim.Session(roof, {}, {})
    steps = [("start", None), (mode, None), down(0, 0), down(length, width), typed("overhang", overhang), typed("eave", eave), down(1, 1), typed("pitch", pitch), ("confirm", None)]
    for event, payload in steps:
        session.apply(event, payload)
    params = session.commit_params()
    tangent = math.tan(math.radians(pitch))
    ridge_along_x = length >= width
    along, span = (length, width) if ridge_along_x else (width, length)
    along, span = along + 2 * overhang, span + 2 * overhang
    run = span / 2 if form == "gable" else span
    low, high = eave - overhang * tangent, eave + (run - overhang) * tangent
    wanted = {"top": high + 0.25, "low": low, "area": along * span / math.cos(math.radians(pitch)), "volume": along * span * 0.25}
    levels = []
    for part in params["parts"]:
        (x, y, z), (w, d, h), yaw, rise = part["origin"], part["extent"], part.get("yaw", 0), part.get("rise", 0)
        for u, v in ((0, 0), (w, 0), (0, d), (w, d)):
            levels.append((round(x + u * math.cos(yaw) - v * math.sin(yaw), 6), round(y + u * math.sin(yaw) + v * math.cos(yaw), 6), z + rise * v / d))
    found = {"top": max(l[2] for l in levels) + 0.25, "low": min(l[2] for l in levels),
             "area": sum(p["extent"][0] * math.hypot(p["extent"][1], p["rise"]) for p in params["parts"]),
             "volume": sum(math.prod(p["extent"]) for p in params["parts"])}
    ridge = [l for l in levels if abs(l[2] - high) < 1e-6]
    met = form != "gable" or (len(ridge) == 4 and len({l[:2] for l in ridge}) == 2)
    good = met and all(abs(found[k] - wanted[k]) < 1e-6 for k in wanted) and abs(params["attributes"]["ridgeHeight"] - wanted["top"]) < 1e-6 and abs(params["attributes"]["surfaceArea"] - wanted["area"]) < 1e-6
    failures += not good
    print(form, "ok" if good else "FAIL", {k: round(v, 4) for k, v in wanted.items()}, "ridge halves meet" if form == "gable" and met else "")
sys.exit(1 if failures else 0)

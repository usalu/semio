"""📝️ The decision notes of a person from its ops: notes.py <id>… replaces the `note` ops of `ops/<id>.json` by one sentence per scale and kind of op (lofts, traced outlines, discs of a body of revolution, removed helper shapes) for the `silhouette` decision, in English and German, naming the shapes by their ids."""
import json, os, sys
VIEW = {"elevation": ("side elevation", "Seitenansicht"), "front": ("front elevation", "Vorderansicht"), "plan": ("plan", "Grundriss")}
for name in sys.argv[1:]:
    path = os.path.join(os.path.dirname(os.path.abspath(__file__)), "ops", f"{name}.json")
    ops = [o for o in json.load(open(path)) if o["op"] != "note"]
    notes = []
    for scale in sorted({o["scale"] for o in ops}, key=int):
        lofts = [o.get("id", o.get("solid")) for o in ops if o["op"] == "loft" and o["scale"] == scale]
        traces = [(o.get("id", o["solids"][0]), o["view"]) for o in ops if o["op"] == "trace" and o["scale"] == scale]
        removed = [(o["id"], o["view"]) for o in ops if o["op"] == "remove" and o["scale"] == scale]
        en, de = [], []
        if lofts:
            en.append(f"Drawn as the lofts of their body solids, one definition for the three views: {', '.join(lofts)}.")
            de.append(f"Als Lofts ihrer Körper gezeichnet, eine Definition für die drei Ansichten: {', '.join(lofts)}.")
        if traces:
            en.append("Drawn as the outline of their body solids in the default pose: " + ", ".join(f"{i} ({VIEW[v][0]})" for i, v in traces) + ".")
            de.append("Als Umriss ihrer Körper in der Grundhaltung gezeichnet: " + ", ".join(f"{i} ({VIEW[v][1]})" for i, v in traces) + ".")
        discs = [o.get("id", o.get("solid")) for o in ops if o["op"] == "discs" and o["scale"] == scale]
        if discs:
            en.append(f"Drawn in the lengths of their body of revolution, one disc per length of the profile: {', '.join(discs)}.")
            de.append(f"In den Längen ihres Drehkörpers gezeichnet, eine Scheibe je Länge des Profils: {', '.join(discs)}.")
        moved = [(o["id"], o["view"]) for o in ops if o["op"] == "set" and o["scale"] == scale]
        if moved:
            en.append("Set by hand onto their body: " + ", ".join(f"{i} ({VIEW[v][0]})" for i, v in moved) + ".")
            de.append("Von Hand auf ihren Körper gesetzt: " + ", ".join(f"{i} ({VIEW[v][1]})" for i, v in moved) + ".")
        if removed:
            en.append("Left out, the body has no such part: " + ", ".join(f"{i} ({VIEW[v][0]})" for i, v in removed) + ".")
            de.append("Weggelassen, der Körper hat kein solches Teil: " + ", ".join(f"{i} ({VIEW[v][1]})" for i, v in removed) + ".")
        if en: notes.append({"op": "note", "scale": scale, "key": "silhouette", "en": " ".join(en), "de": " ".join(de)})
    open(path, "w").write("[\n" + ",\n".join("  " + json.dumps(o, ensure_ascii=False) for o in ops + notes) + "\n]\n")
    print(name, len(ops), "ops,", len(notes), "notes")

import json, pathlib
here = pathlib.Path(__file__).parent
root = pathlib.Path("/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏭️process/🧩️extensions")
labels = {"metal": ("🔩️metal", "Metal", "Metall"), "wood": ("🪵️wood", "Wood", "Holz"), "concrete": ("🧱️concrete", "Concrete", "Beton"), "robotic": ("🤖️robotic", "Robotic", "Robotik")}
for cid, (folder, en, de) in labels.items():
    machines_json = (here / "🗑️generated" / "ext-json" / f"{cid}.json").read_text()
    json.loads(machines_json)
    path = root / folder / "🧩️component" / "🔣️.json"
    descriptor = json.loads(path.read_text())
    payload = descriptor["manifest"]["topicContributions"][0]["payload"]
    payload["label"] = {"en": en, "de": de}
    payload["machinesJson"] = machines_json
    path.write_text(json.dumps(descriptor, indent=2, ensure_ascii=False) + "\n")
    machines = json.loads(machines_json)
    rules = [rule for machine in machines for capability in machine["capabilities"] for rule in capability["rules"]]
    print(cid, len(machines), sum(len(m["capabilities"]) for m in machines), len(rules), sum(r["severity"] == "warning" for r in rules))

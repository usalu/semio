"""🔥️ Independent Python oracle of the CPU rule of remote-execution headroom (standard library only): saturated = load is not null and load * 1000 >= max(1, cores) * ceilingPermille. usage: 🐍️.py <schema.json> <vectors.json> prints {"saturation": [...]}."""
import json, sys

policy = json.load(open(sys.argv[1]))["definitions"]["Policy"]["const"]
vectors = json.load(open(sys.argv[2]))
sat = [row["load"] is not None and row["load"] * 1000 >= max(1, row["cores"]) * policy["loadPerCoreCeilingPermille"] for row in vectors["saturation"]]
print(json.dumps({"saturation": sat}))

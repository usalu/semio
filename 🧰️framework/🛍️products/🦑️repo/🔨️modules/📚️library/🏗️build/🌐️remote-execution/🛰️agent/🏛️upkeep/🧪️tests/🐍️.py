"""🏛️ Independent oracle of the coordinator's upkeep: a coordinator registers no worker, keeps its own tools current and never counts as a machine that serves others."""
import json
import pathlib

here = pathlib.Path(__file__).parent
fixture = json.loads((here / "🔣️.json").read_text(encoding="utf-8"))
suffix = "-server"
print(json.dumps([{"origin": case["origin"], "coordinator": case["origin"].endswith(suffix), "registers": not case["origin"].endswith(suffix), "servesOthers": not case["origin"].endswith(suffix)} for case in fixture["cases"]]))

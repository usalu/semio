from pathlib import Path
import importlib.util, json
root = Path(__file__).parent
spec = importlib.util.spec_from_file_location("census", root / "native-family-census.py")
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
for case in json.loads((root / "native-scene-events.json").read_text()):
    actual = module.inspect_pages(case["events"], "w1")["pageDrainPass"]
    assert actual == case["expected"], case["name"]
print("scene events: all cases pass")

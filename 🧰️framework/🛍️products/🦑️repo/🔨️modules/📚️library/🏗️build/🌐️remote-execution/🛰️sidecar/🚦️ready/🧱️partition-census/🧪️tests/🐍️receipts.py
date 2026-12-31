"""🐍️ Independent model: what a partition folder says of its receipt and its backing."""
import json, pathlib, sys

for folder in sys.argv[1:]:
    path = pathlib.Path(folder)
    try:
        value = json.loads((path / "image.json").read_text())
        receipt = "readable" if type(value.get("maximumPhysicalBytes")) is int and value["maximumPhysicalBytes"] > 0 else "unreadable"
    except FileNotFoundError:
        receipt = "missing"
    except ValueError:
        receipt = "unreadable"
    anchor = path / "fixed.dir"
    backing = ("folder" if anchor.stat().st_size else "empty") if anchor.exists() else "image" if (path / "fixed.dmg").exists() else "none"
    print(json.dumps({"receipt": receipt, "backing": backing}))

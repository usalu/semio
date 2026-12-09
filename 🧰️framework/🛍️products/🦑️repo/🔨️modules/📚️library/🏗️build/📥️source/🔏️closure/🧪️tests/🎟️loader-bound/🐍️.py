"""🎫️ Language-agnostic check: the captured runtime entry admits the closure loader bound."""
import json, pathlib, sys
here = pathlib.Path(__file__).resolve()
root = next(p for p in here.parents if (p / "go.work").exists())
closure = json.loads((here.parents[2] / "🧬️schema" / "🔣️.json").read_text())
entry = json.loads((root / "🧰️framework/🔨️modules/🏃️process/🎛️owned-execution/📥️capture/🚪️entry/🧬️schema/🔣️.json").read_text())
bound = closure["definitions"]["Policy"]["const"]["maximumLoaderBytes"]
ok = entry["definitions"]["Policy"]["const"]["maximumLoaderBytes"] >= bound and entry["definitions"]["Command"]["properties"]["arguments"]["items"]["maxLength"] >= bound
print("ok" if ok else "entry loader bound below closure bound")
sys.exit(0 if ok else 1)

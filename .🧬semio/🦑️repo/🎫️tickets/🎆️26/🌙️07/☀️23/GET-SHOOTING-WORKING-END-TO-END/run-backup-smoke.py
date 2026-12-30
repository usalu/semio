from pathlib import Path
import argparse
import runpy

ticket = Path(__file__).resolve().parent
parser = argparse.ArgumentParser(add_help=False)
parser.add_argument("--bridge", action="store_true")
args, remaining = parser.parse_known_args()
runner = runpy.run_path(str(ticket / "run-browser-acceptance.py"))
bridge = runner["ASSETS"] / "🌱️metabolism/🎨️representation/🌉️bridge/🧊️bridge.glb"
case = ("backup-smoke.ts", str(bridge)) if args.bridge else ("backup-smoke.ts",)
raise SystemExit(runner["main"](remaining, cases={"backup": case}, timeout=600))

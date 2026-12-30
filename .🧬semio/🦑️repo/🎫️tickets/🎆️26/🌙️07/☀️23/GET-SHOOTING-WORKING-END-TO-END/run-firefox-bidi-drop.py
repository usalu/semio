from pathlib import Path
import runpy

TICKET = Path(__file__).resolve().parent

def main():
    runner = runpy.run_path(str(TICKET / "run-browser-acceptance.py"))
    launch = runner["main"]
    scope = launch.__globals__
    scope["CASES"] = {"firefox-stock-dom-drop": ("firefox-bidi-drop.ts", str(scope["FOREST"]))}
    return launch()

if __name__ == "__main__":
    raise SystemExit(main())

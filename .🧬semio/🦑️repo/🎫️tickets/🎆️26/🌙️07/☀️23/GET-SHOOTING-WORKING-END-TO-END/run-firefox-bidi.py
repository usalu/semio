from pathlib import Path
import runpy

TICKET = Path(__file__).resolve().parent

def main():
    runner = runpy.run_path(str(TICKET / "run-browser-acceptance.py"))
    launch = runner["main"]
    launch.__globals__["CASES"] = {"firefox-stock": ("firefox-bidi-smoke.ts",)}
    return launch()

if __name__ == "__main__":
    raise SystemExit(main())

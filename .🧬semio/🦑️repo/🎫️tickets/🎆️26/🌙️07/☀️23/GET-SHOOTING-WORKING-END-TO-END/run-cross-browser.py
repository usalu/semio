from pathlib import Path
import os
import runpy

TICKET = Path(__file__).resolve().parent

def main():
    runner = runpy.run_path(str(TICKET / "run-browser-acceptance.py"))
    launch = runner["main"]
    scope = launch.__globals__
    scope["CASES"] = {
        engine: ("cross-browser-smoke.ts", engine, str(scope["FOREST"]))
        for engine in ("chromium", "firefox", "webkit")
    }
    key = "PLAYWRIGHT_BROWSERS_PATH"
    prior = os.environ.get(key)
    os.environ[key] = str(scope["WORKSPACE"] / ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright")
    try:
        return launch()
    finally:
        if prior is None:
            os.environ.pop(key, None)
        else:
            os.environ[key] = prior

if __name__ == "__main__":
    raise SystemExit(main())

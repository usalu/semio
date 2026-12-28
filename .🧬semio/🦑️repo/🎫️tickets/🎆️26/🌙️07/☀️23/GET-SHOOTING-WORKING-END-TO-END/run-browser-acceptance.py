from argparse import ArgumentParser
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
import os
from pathlib import Path
import subprocess
from threading import Thread
from urllib.parse import quote

TICKET = Path(__file__).resolve().parent
WORKSPACE = next(parent for parent in TICKET.parents if (parent / "🧰️framework").is_dir())
ASSETS = WORKSPACE / "🧰️framework/🔨️modules/🖼️assets"
FOREST = ASSETS / "🏚️abbau-aufbau/◀️hexagonal-cut-concrete-forest-left.glb"
CASES = {
    "release": ("browser-acceptance.ts", "--release-baseline"),
    "forest": ("browser-acceptance.ts", str(FOREST)),
    "import-retry": ("import-retry-acceptance.ts", str(FOREST)),
    "model-formats": ("model-formats-acceptance.ts",),
    "geometry": ("geometry-acceptance.ts", str(FOREST)),
    "bridge": ("browser-acceptance.ts", str(ASSETS / "🌱️metabolism/🎨️representation/🌉️bridge/🧊️bridge.glb"), "--byte-file"),
    "keyboard": ("keyboard-acceptance.ts",),
    "mobile": ("mobile-acceptance.ts", str(FOREST)),
    "multi-shot": ("multi-shot-acceptance.ts",),
    "startup": ("startup-perf.ts",),
}

def main():
    parser = ArgumentParser()
    parser.add_argument("site", type=Path)
    parser.add_argument("--entry", default="index.html")
    parser.add_argument("--case", action="append", choices=CASES)
    parser.add_argument("--chrome", type=Path)
    parser.add_argument("--asset-fallback", type=Path, help="Supply known catalog assets while checking a raw build")
    args = parser.parse_args()
    site = args.site.resolve(strict=True)
    entry = (site / args.entry).resolve(strict=True)
    if not entry.is_relative_to(site) or not entry.is_file():
        parser.error("Entry must be a file inside the served package.")
    fallback = args.asset_fallback.resolve(strict=True) if args.asset_fallback else None

    class PackageHandler(SimpleHTTPRequestHandler):
        def translate_path(self, request_path):
            path = Path(super().translate_path(request_path))
            if not path.resolve().is_relative_to(site):
                return str(site / "_unavailable")
            relative = path.relative_to(site)
            if fallback and not path.exists() and relative.parts[:1] in (("mesh",), ("🖼️assets",)):
                known_asset = (fallback / relative).resolve()
                if known_asset.is_relative_to(fallback) and known_asset.is_file():
                    return str(known_asset)
            return str(path)

        def log_message(self, _format, *_args):
            pass

    environment = os.environ.copy()
    if args.chrome:
        environment["CHROME_PATH"] = str(args.chrome.resolve(strict=True))
    with ThreadingHTTPServer(("127.0.0.1", 0), partial(PackageHandler, directory=site)) as server:
        server_thread = Thread(target=server.serve_forever, daemon=True)
        server_thread.start()
        url = f"http://127.0.0.1:{server.server_port}/{quote(entry.relative_to(site).as_posix())}"
        if fallback:
            print(f"Serving missing catalog assets from {fallback}", flush=True)
        failures = []
        try:
            for case in args.case or CASES:
                script, *options = CASES[case]
                print(f"Checking {case} at {url}", flush=True)
                command = ["repo", "tools", "exec", "--light", "bun", "--", str(TICKET / script), url, *options]
                try:
                    result = subprocess.run(command, cwd=WORKSPACE, env=environment, timeout=360)
                    if result.returncode:
                        failures.append(case)
                except subprocess.TimeoutExpired:
                    print(f"{case} exceeded its 360-second timeout", flush=True)
                    failures.append(case)
        finally:
            server.shutdown()
            server_thread.join()
    print("Failed cases " + ", ".join(failures) if failures else "All selected browser acceptance cases passed.")
    return int(bool(failures))

if __name__ == "__main__":
    raise SystemExit(main())

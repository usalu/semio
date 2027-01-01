from argparse import ArgumentParser
from functools import partial
from hashlib import sha256
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from io import BytesIO
import json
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
    "accessibility": ("accessibility-acceptance.ts",),
    "contrast": ("contrast-sample.ts",),
    "pages-entry": ("pages-entry-acceptance.ts",),
    "worker-recovery": ("worker-recovery-acceptance.ts",),
    "library-handover": ("library-handover-acceptance.ts",),
}
DIAGNOSTICS = {
    "shadow": ("shadow-browser-acceptance.ts",),
    "dxf-scale": ("dxf-scale-acceptance.ts",),
    "layer-opacity": ("layer-opacity-acceptance.ts",),
    "shot-assembly": ("shot-assembly-acceptance.ts",),
    "shot-cutter": ("shot-assembly-acceptance.ts", "--cutters"),
    "shot-brep": ("shot-assembly-acceptance.ts", "--brep"),
    "shot-polyhedron": ("shot-assembly-acceptance.ts", "--polyhedron"),
    "shot-spheres": ("shot-assembly-acceptance.ts", "--spheres"),
    "in-flight-recovery": ("in-flight-recovery-acceptance.ts",),
    "repeated-recovery": ("repeated-recovery-acceptance.ts",),
}

def main(argv=None, *, cases=None, timeout=360):
    cases = CASES if cases is None else cases
    available = {**cases, **DIAGNOSTICS} if cases is CASES else cases
    parser = ArgumentParser()
    parser.add_argument("site", type=Path)
    parser.add_argument("--entry", default="index.html")
    parser.add_argument("--case", action="append", choices=available)
    parser.add_argument("--chrome", type=Path)
    parser.add_argument("--max-response-bytes", type=int, help="Limit receipt-owned GET bodies served for a single cold run")
    serving = parser.add_mutually_exclusive_group()
    serving.add_argument("--asset-fallback", type=Path, help="Supply known catalog assets while checking a raw build")
    serving.add_argument("--receipt-sha256", help="Serve only files that match this accepted receipt")
    args = parser.parse_args(argv)
    selected = args.case or cases
    if "shadow" in selected and args.receipt_sha256 is None:
        parser.error("The shadow case requires a Pages candidate receipt digest.")
    if "dxf-scale" in selected and args.receipt_sha256 is None:
        parser.error("The DXF scale case requires a Pages candidate receipt digest.")
    if args.max_response_bytes is not None and (args.receipt_sha256 is None or len(selected) != 1 or args.max_response_bytes <= 0):
        parser.error("A positive response budget requires a receipt and exactly one case.")
    site = args.site.resolve(strict=True)
    entry = (site / args.entry).resolve(strict=True)
    if not entry.is_relative_to(site) or not entry.is_file():
        parser.error("Entry must be a file inside the served package.")
    fallback = args.asset_fallback.resolve(strict=True) if args.asset_fallback else None
    faults = []
    response_sizes = [] if args.max_response_bytes is not None else None
    handler = package_handler(site, fallback, args.receipt_sha256, faults, response_sizes=response_sizes)
    environment = os.environ.copy()
    if args.chrome:
        environment["CHROME_PATH"] = str(args.chrome.resolve(strict=True))
    environment["SEMIO_PAGES_NATIVE_FALLBACK"] = "1" if args.receipt_sha256 is not None else "0"
    with ThreadingHTTPServer(("127.0.0.1", 0), handler) as server:
        server.daemon_threads = False
        server_thread = Thread(target=server.serve_forever, daemon=True)
        server_thread.start()
        url = f"http://127.0.0.1:{server.server_port}/{quote(entry.relative_to(site).as_posix())}"
        if fallback:
            print(f"Serving missing catalog assets from {fallback}", flush=True)
        failures = []
        try:
            for case in selected:
                script, *options = available[case]
                print(f"Checking {case} at {url}", flush=True)
                command = ["repo", "tools", "exec", "--light", "bun", "--", str(TICKET / script), url, *options]
                try:
                    result = subprocess.run(command, cwd=WORKSPACE, env=environment, timeout=timeout)
                    if result.returncode:
                        failures.append(case)
                except subprocess.TimeoutExpired:
                    print(f"{case} exceeded its {timeout}-second timeout", flush=True)
                    failures.append(case)
        finally:
            server.shutdown()
            server_thread.join()
    if response_sizes is not None:
        total = sum(response_sizes)
        print(f"Cold response bodies {total} bytes across {len(response_sizes)} requests, budget {args.max_response_bytes} bytes")
        if not response_sizes or total > args.max_response_bytes:
            failures.append("cold response budget")
    if faults:
        print("Pages receipt faults " + ", ".join(sorted(set(faults))))
        failures.append("Pages receipt")
    print("Failed cases " + ", ".join(failures) if failures else "All selected browser acceptance cases passed.")
    if args.receipt_sha256 and not faults and "cold response budget" not in failures:
        for case in selected:
            if case not in failures:
                print(f"Shooting browser case v1 {args.receipt_sha256} {case}", flush=True)
        if not failures:
            print(f"Shooting browser cases v1 {args.receipt_sha256} {' '.join(selected)}", flush=True)
    return int(bool(failures))


def package_handler(site, fallback, receipt_sha256, faults, *, response_sizes=None):
    files = None
    if receipt_sha256 is not None:
        receipt = (site / ".semio-site.json").read_bytes()
        if sha256(receipt).hexdigest() != receipt_sha256:
            raise ValueError("Pages receipt differs from the accepted digest")
        files = {entry["path"]: entry for entry in json.loads(receipt)["files"]}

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

        def send_head(self):
            if files is None:
                return super().send_head()
            path = Path(super().translate_path(self.path))
            if self.path.partition("?")[0].endswith("/"):
                path /= "index.html"
            relative = path.relative_to(site).as_posix()
            pinned = files.get(relative)
            status = 200
            if pinned is None:
                path = site / "404.html"
                relative = "404.html"
                pinned = files.get(relative)
                status = 404
            if pinned is None:
                self.send_error(404)
                return None
            try:
                if path.resolve(strict=True) != path:
                    raise ValueError("Redirected file")
                payload = path.read_bytes()
                if len(payload) != pinned["bytes"] or sha256(payload).hexdigest() != pinned["sha256"]:
                    raise ValueError("Receipt mismatch")
            except (OSError, ValueError):
                faults.append(relative)
                self.send_error(409, "Pages candidate file changed")
                return None
            if response_sizes is not None and self.command == "GET":
                response_sizes.append(len(payload))
            self.send_response(status)
            self.send_header("Content-Type", self.guess_type(str(path)))
            self.send_header("Content-Length", str(len(payload)))
            self.end_headers()
            return BytesIO(payload)

    return partial(PackageHandler, directory=site)

if __name__ == "__main__":
    raise SystemExit(main())

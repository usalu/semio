"""🧪️ Serve an exact Pages candidate for the real local browser smoke test."""

import argparse
from contextlib import contextmanager, ExitStack
from functools import partial
from hashlib import sha256
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
import json
import os
from pathlib import Path
import subprocess
from threading import Event, Thread
from urllib.parse import unquote, urlsplit
from uuid import uuid4


SCENARIOS = {
    "site": "🧪️pages-smoke.ts",
    "route-interrupt": "🧪️pages-route-interrupt.ts",
    "world-delayed-mesh": "🧪️pages-world-delayed-mesh.ts",
    "world-mesh-progress": "🧪️pages-world-mesh-progress.ts",
    "pick": "🧪️pages-pick.ts",
    "linked-grip": "🧪️pages-linked-grip.ts",
    "canvas-pan": "🧪️pages-canvas-pan.ts",
    "history": "🧪️pages-edit-history.ts",
    "persistence": "🧪️pages-persistence.ts",
    "inspection": "🧪️pages-inspection.ts",
    "roles": "🧪️pages-roles.ts",
    "folder-tabs": "🧪️pages-folder-tabs.ts",
    "mesh": "🧪️mesh-picker-smoke.ts",
    "stored-mesh": "🧪️pages-stored-mesh.ts",
    "stored-mesh-catalog": "🧪️pages-stored-mesh.ts",
    "brep-roundtrip": "🧪️pages-brep-roundtrip.ts",
    "puzzle-catalog": "🧪️pages-puzzle-catalog.ts",
    "puzzle-catalog-zip": "🧪️pages-puzzle-catalog.ts",
    "puzzle3d-catalog": "🧪️pages-puzzle3d-catalog.ts",
    "performance": "🧪️pages-performance.ts",
    "interaction-performance": "🧪️pages-interaction-performance.ts",
    "visual": "🧪️pages-world-visual.ts",
    "startup-layout": "🧪️pages-startup-layout.ts",
}


MEASUREMENT_SCENARIOS = {"performance", "interaction-performance", "startup-layout"}

class PageRequests(SimpleHTTPRequestHandler):
    """🗒️ Keep the transcript focused on failed requests and browser checks."""

    protocol_version = "HTTP/1.1"

    def log_request(self, code="-", size="-"):
        if isinstance(code, int) and code >= 400:
            super().log_request(code, size)


MESH_PROGRESS_BYTES = 4096
MESH_PROGRESS_RELEASE = "/__semio_test_release_world_mesh"


class StreamingMeshRequests(PageRequests):
    """🎛️ Hold one authored World response after sending its first bytes."""

    def __init__(self, *args, mesh_path, release, **kwargs):
        self.mesh_path = mesh_path
        self.release = release
        super().__init__(*args, **kwargs)

    def do_POST(self):
        if self.path != MESH_PROGRESS_RELEASE:
            self.send_error(404)
            return
        self.release.set()
        self.send_response(204)
        self.end_headers()

    def copyfile(self, source, outputfile):
        if unquote(urlsplit(self.path).path) != self.mesh_path:
            return super().copyfile(source, outputfile)
        try:
            outputfile.write(source.read(MESH_PROGRESS_BYTES))
            outputfile.flush()
            if self.release.wait(timeout=45):
                super().copyfile(source, outputfile)
            else:
                self.close_connection = True
        except (BrokenPipeError, ConnectionResetError):
            self.close_connection = True


@contextmanager
def serve_pages(handler):
    """🗺️ Run a loopback-only server for the lifetime of a browser scenario."""
    with ThreadingHTTPServer(("127.0.0.1", 0), handler) as server:
        thread = Thread(target=server.serve_forever, daemon=True)
        thread.start()
        try:
            yield f"http://127.0.0.1:{server.server_port}/"
        finally:
            server.shutdown()
            thread.join()


def main():
    """🌐️ Run browser smokes against the selected candidate, pinned by its publisher receipt."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("candidate", type=Path)
    parser.add_argument("--channel", default="chrome")
    parser.add_argument("--puzzle-candidate", type=Path, help="Serve a managed Puzzle 5D browser build to consume the exact Block ZIP in puzzle-catalog-zip.")
    parser.add_argument("--puzzle3d-candidate", type=Path, help="Serve a Puzzle 3D browser build to consume the exact Block catalog file in puzzle3d-catalog.")
    parser.add_argument("--scenario", action="append", choices=SCENARIOS, help="Smoke to run. Repeat this option for multiple scenarios. The default is site.")
    arguments = parser.parse_args()
    candidate = arguments.candidate.resolve(strict=True)
    generated = Path(__file__).parent / "🗑️generated"
    if generated.resolve().is_relative_to(candidate):
        raise ValueError("Browser measurements and diagnostics must be outside the candidate")
    run_id = uuid4().hex
    measurements = []
    receipt = candidate / ".semio-site.json"
    old_digest = sha256(receipt.read_bytes()).hexdigest()
    scenarios = arguments.scenario or ["site"]
    stored_catalog = "stored-mesh-catalog" in scenarios
    if stored_catalog and (arguments.puzzle_candidate is None or arguments.puzzle3d_candidate is None):
        parser.error("--scenario stored-mesh-catalog requires both Puzzle consumer candidates")
    consumers = {}
    for plugin, path, scenario, option in (
        ("puzzle5d", arguments.puzzle_candidate, "puzzle-catalog-zip", "--puzzle-candidate"),
        ("puzzle3d", arguments.puzzle3d_candidate, "puzzle3d-catalog", "--puzzle3d-candidate"),
    ):
        if path is None:
            continue
        if scenario not in scenarios and not stored_catalog:
            parser.error(f"{option} requires --scenario {scenario}")
        puzzle = path.resolve(strict=True)
        route = f"{plugin}/" if (puzzle / plugin / "index.html").is_file() else ""
        puzzle_receipt = puzzle / ".semio-site.json"
        if puzzle_receipt.is_file():
            if not route:
                parser.error(f"{option} requires a published {plugin} route")
        else:
            puzzle_receipt = puzzle / ".semio-artifact.json"
            if not puzzle_receipt.is_file() or json.loads(puzzle_receipt.read_bytes()).get("owner") != f"os-dev:{plugin}:react":
                parser.error(f"{option} requires a managed {plugin} React browser build or a published site")
        consumers[plugin] = (puzzle, route, puzzle_receipt, sha256(puzzle_receipt.read_bytes()).hexdigest())
    if arguments.channel in {"firefox", "webkit"} and any(scenario not in {"site", "route-interrupt"} for scenario in scenarios):
        parser.error("Firefox and WebKit support the site and route-interrupt scenarios")
    smoke_scripts = [
        Path(__file__).with_name(SCENARIOS[name]).resolve(strict=True) for name in scenarios
    ]

    release = None
    if "world-mesh-progress" in scenarios:
        if scenarios != ["world-mesh-progress"]:
            parser.error("Run world-mesh-progress by itself so the held response cannot affect other scenarios")
        delivery = json.loads(Path(__file__).with_name("🔣️forest-mesh-delivery.json").read_bytes())["delivery"]
        asset = candidate / delivery.lstrip("/")
        if not asset.is_file() or asset.stat().st_size <= MESH_PROGRESS_BYTES:
            raise FileNotFoundError(f"Missing full forest mesh at {asset}")
        release = Event()
        handler = partial(StreamingMeshRequests, directory=str(candidate), mesh_path=delivery, release=release)
    else:
        handler = partial(PageRequests, directory=str(candidate))
    with ExitStack() as servers:
        origin = servers.enter_context(serve_pages(handler))
        print(f"Testing Pages candidate at {origin}", flush=True)
        consumer_origins = {}
        for plugin, (puzzle, route, _, _) in consumers.items():
            address = servers.enter_context(serve_pages(partial(PageRequests, directory=str(puzzle))))
            consumer_origins[plugin] = address + route
            print(f"Testing {plugin} consumer at {consumer_origins[plugin]}", flush=True)
        try:
            for ordinal, (scenario, smoke) in enumerate(zip(scenarios, smoke_scripts, strict=True), 1):
                name = f"{run_id}-{ordinal}-{scenario}"
                diagnostics = generated / "browser-failures" / name
                metrics = generated / "browser-performance" / f"{name}.json"
                subprocess.run(
                    ["repo", "tools", "exec", "--light", "bun", "--", str(smoke), origin, arguments.channel],
                    check=True,
                    env={
                        **os.environ,
                        "SEMIO_BROWSER_DIAGNOSTICS": str(diagnostics),
                        "SEMIO_BROWSER_METRICS": str(metrics),
                        "SEMIO_MESH_PROGRESS_BYTES": str(MESH_PROGRESS_BYTES),
                        "SEMIO_MESH_PROGRESS_RELEASE": MESH_PROGRESS_RELEASE,
                        "SEMIO_PUZZLE_CATALOG_BUNDLE": "1" if scenario == "puzzle-catalog-zip" else "0",
                        "SEMIO_PUZZLE_CATALOG_CONSUMER": consumer_origins.get("puzzle5d", "") if scenario == "puzzle-catalog-zip" else "",
                        "SEMIO_PUZZLE3D_CATALOG_CONSUMER": consumer_origins.get("puzzle3d", "") if scenario == "puzzle3d-catalog" else "",
                        "SEMIO_STORED_MESH_PUZZLE3D": consumer_origins.get("puzzle3d", "") if scenario == "stored-mesh-catalog" else "",
                        "SEMIO_STORED_MESH_PUZZLE5D": consumer_origins.get("puzzle5d", "") if scenario == "stored-mesh-catalog" else "",
                    },
                )
                if scenario in MEASUREMENT_SCENARIOS:
                    if not metrics.is_file():
                        raise RuntimeError(f"{scenario} produced no measurement report")
                    measurements.append((scenario, metrics))
        finally:
            if release is not None:
                release.set()


    if sha256(receipt.read_bytes()).hexdigest() != old_digest:
        raise RuntimeError("The publisher receipt changed during the browser smoke")
    consumer_digests = {}
    for plugin, (_, _, puzzle_receipt, digest) in consumers.items():
        if sha256(puzzle_receipt.read_bytes()).hexdigest() != digest:
            raise RuntimeError(f"The {plugin} build receipt changed during the browser smoke")
        consumer_digests[plugin] = digest
    for scenario, metrics in measurements:
        report = json.loads(metrics.read_text())
        if report.get("scenario", scenario) != scenario:
            raise RuntimeError(f"Unexpected scenario in {metrics}")
        report["scenario"] = scenario
        report["candidate"] = str(candidate)
        report["receiptSha256"] = old_digest
        metrics.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({
        "candidate": str(candidate),
        "receiptSha256": old_digest,
        "channel": arguments.channel,
        "scenarios": scenarios,
        "puzzleReceiptSha256": consumer_digests.get("puzzle5d"),
        "puzzle3dReceiptSha256": consumer_digests.get("puzzle3d"),
        "measurements": [str(path) for _, path in measurements],
        "instrumented": bool(os.environ.get("SEMIO_DIAGNOSE_AUTHORED_PICKER_ASSET")),
    }))


if __name__ == "__main__":
    main()

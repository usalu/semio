"""🧪️ Serve an exact Pages candidate for the real local browser smoke test."""

import argparse
from contextlib import contextmanager, ExitStack
from functools import partial
from hashlib import sha256
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
import json
import os
from pathlib import Path
import runpy
import subprocess
import sys
from tempfile import TemporaryDirectory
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
    "world-menu": "🧪️press-release-sweep.ts",
    "canvas-pan": "🧪️pages-canvas-pan.ts",
    "history": "🧪️pages-edit-history.ts",
    "block-german-import-cancel": "🧪️block-german-import-cancel.ts",
    "block2d-exchange": "🧪️block2d-exchange-mounted.ts",
    "block2d-puzzle2d": "🧪️block2d-puzzle2d-mounted.ts",
    "persistence": "🧪️pages-persistence.ts",
    "webkit-persistence": "🧪️webkit-persistence.ts",
    "persistence-probe": "🧪️persistence-probe.ts",
    "inspection": "🧪️pages-inspection.ts",
    "roles": "🧪️pages-roles.ts",
    "folder-tabs": "🧪️pages-folder-tabs.ts",
    "mesh": "🧪️mesh-picker-smoke.ts",
    "offline-mesh-export": "🧪️offline-mesh-export.ts",
    "stored-mesh": "🧪️pages-stored-mesh.ts",
    "stored-mesh-catalog": "🧪️pages-stored-mesh.ts",
    "placed-brep-puzzle": "🧪️pages-placed-brep-puzzle.ts",
    "brep-roundtrip": "🧪️pages-brep-roundtrip.ts",
    "brep-3d-puzzle": "🧪️pages-brep-roundtrip.ts",
    "brep-5d-picker": "🧪️pages-block5d-brep-picker.ts",
    "retained-brep": "🧪️pages-retained-brep.ts",
    "puzzle-catalog": "🧪️pages-puzzle-catalog.ts",
    "puzzle-catalog-zip": "🧪️pages-puzzle-catalog.ts",
    "puzzle-streamed-stl": "🧪️pages-puzzle-catalog.ts",
    "puzzle3d-catalog": "🧪️pages-puzzle3d-catalog.ts",
    "performance": "🧪️pages-performance.ts",
    "interaction-performance": "🧪️pages-interaction-performance.ts",
    "visual": "🧪️pages-world-visual.ts",
    "startup-layout": "🧪️pages-startup-layout.ts",
}


PUZZLE2D_SCENARIOS = {"block2d-puzzle2d"}
PUZZLE3D_SCENARIOS = {"puzzle3d-catalog", "brep-3d-puzzle"}
PUZZLE5D_SCENARIOS = {"puzzle-catalog-zip", "brep-5d-picker", "puzzle-streamed-stl"}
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
    parser.add_argument("--puzzle-candidate", type=Path, help="Serve a managed Puzzle 5D browser build to consume the exact Block catalog download.")
    parser.add_argument("--puzzle2d-candidate", type=Path, help="Serve a Puzzle 2D browser build to consume the exact Block catalog file.")
    parser.add_argument("--puzzle3d-candidate", type=Path, help="Serve a Puzzle 3D browser build to consume the exact Block catalog file in puzzle3d-catalog.")
    parser.add_argument("--scenario", action="append", choices=SCENARIOS, help="Smoke to run. Repeat this option for multiple scenarios. The default is site.")
    arguments = parser.parse_args()
    candidate = arguments.candidate.resolve(strict=True)
    generated = Path(__file__).parent / "🗑️generated"
    if generated.resolve().is_relative_to(candidate):
        raise ValueError("Browser measurements and diagnostics must be outside the candidate")
    run_id = uuid4().hex
    measurements = []
    failed = []
    receipt = candidate / ".semio-site.json"
    old_digest = sha256(receipt.read_bytes()).hexdigest()
    scenarios = arguments.scenario or ["site"]
    stored_catalog = bool({"stored-mesh-catalog", "placed-brep-puzzle"}.intersection(scenarios))
    if "puzzle-streamed-stl" in scenarios and arguments.puzzle_candidate is None:
        parser.error("--scenario puzzle-streamed-stl requires --puzzle-candidate")
    if "block2d-puzzle2d" in scenarios and arguments.puzzle2d_candidate is None:
        parser.error("--scenario block2d-puzzle2d requires --puzzle2d-candidate")
    if "brep-3d-puzzle" in scenarios and arguments.puzzle3d_candidate is None:
        parser.error("--scenario brep-3d-puzzle requires --puzzle3d-candidate")
    if stored_catalog and (arguments.puzzle_candidate is None or arguments.puzzle3d_candidate is None):
        parser.error("Placed BRep and stored-mesh catalog handoffs require both Puzzle consumer candidates")
    consumers = {}
    for plugin, path, supported, option in (
        ("puzzle2d", arguments.puzzle2d_candidate, PUZZLE2D_SCENARIOS, "--puzzle2d-candidate"),
        ("puzzle5d", arguments.puzzle_candidate, PUZZLE5D_SCENARIOS, "--puzzle-candidate"),
        ("puzzle3d", arguments.puzzle3d_candidate, PUZZLE3D_SCENARIOS, "--puzzle3d-candidate"),
    ):
        if path is None:
            continue
        if not supported.intersection(scenarios) and not stored_catalog:
            parser.error(f"{option} requires a consumer scenario ({', '.join(sorted(supported))})")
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
    if arguments.channel in {"firefox", "webkit"} and any(scenario not in {"site", "route-interrupt", "persistence", "webkit-persistence"} for scenario in scenarios):
        parser.error("Firefox and WebKit support the site, route-interrupt and persistence scenarios")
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
        browser_environment = {}
        if arguments.channel == "firefox" and sys.platform == "darwin":
            generated.mkdir(exist_ok=True)
            profile = Path(servers.enter_context(TemporaryDirectory(prefix="firefox-", dir=generated)))
            for variable, name in (("MOZ_APP_DATA", "data"), ("MOZ_LOCAL_APP_DATA", "cache")):
                path = profile / name
                path.mkdir()
                browser_environment[variable] = str(path.resolve())
        mesh_fixtures = None
        if "mesh" in scenarios and (
            os.environ.get("SEMIO_MESH_PICK_FORMAT", "obj") != "obj"
            or os.environ.get("SEMIO_MESH_PICK_VARIANT") == "obj-companions"
        ):
            generated.mkdir(exist_ok=True)
            folder = servers.enter_context(TemporaryDirectory(prefix="mesh-formats-", dir=generated))
            mesh_fixtures = Path(folder).resolve()
            prepare = runpy.run_path(str(Path(__file__).with_name("🐍️prepare-mesh-fixtures.py")))
            prepare["prepare_mesh_fixtures"](mesh_fixtures)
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
                smoke_arguments = [origin, arguments.channel]
                if scenario == "block2d-puzzle2d":
                    smoke_arguments = [origin, consumer_origins["puzzle2d"], arguments.channel]
                if scenario == "world-menu":
                    world_cases = (
                        "long:block3d:marker", "long:block5d:marker",
                        "keyboard:block3d:marker", "keyboard:block3d:selected-marker",
                        "keyboard:block5d:marker", "keyboard:block5d:selected-marker",
                    )
                    smoke_arguments = [origin, str(diagnostics), ";".join(world_cases)]
                status = subprocess.run(
                    ["repo", "tools", "exec", "--light", "bun", "--", str(smoke), *smoke_arguments],
                    env={
                        **os.environ,
                        **browser_environment,
                        "PLAYWRIGHT_BROWSERS_PATH": os.environ.get("PLAYWRIGHT_BROWSERS_PATH") or str(Path(".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright").resolve()),
                        "SEMIO_MESH_PICK_FIXTURES": str(mesh_fixtures) if mesh_fixtures else "",
                        "SEMIO_OFFLINE_MESH_EXPORT": "1" if scenario == "offline-mesh-export" else "",
                        "SEMIO_BROWSER_DIAGNOSTICS": str(diagnostics),
                        "SEMIO_BROWSER_METRICS": str(metrics),
                        "SEMIO_ENFORCE_WORLD_MENUS": "1" if scenario == "world-menu" else "",
                        "SEMIO_BROWSER_CHANNEL": arguments.channel,
                        "SEMIO_MESH_PROGRESS_BYTES": str(MESH_PROGRESS_BYTES),
                        "SEMIO_MESH_PROGRESS_RELEASE": MESH_PROGRESS_RELEASE,
                        "SEMIO_PUZZLE_CATALOG_BUNDLE": "1" if scenario == "puzzle-catalog-zip" else "0",
                        "SEMIO_PUZZLE_CATALOG_STREAM_STL": "1" if scenario == "puzzle-streamed-stl" else "",
                        "SEMIO_PUZZLE_CATALOG_CONSUMER": consumer_origins.get("puzzle5d", "") if scenario in PUZZLE5D_SCENARIOS else "",
                        "SEMIO_BREP_PUZZLE3D_CONSUMER": consumer_origins.get("puzzle3d", "") if scenario == "brep-3d-puzzle" else "",
                        "SEMIO_PUZZLE3D_CATALOG_CONSUMER": consumer_origins.get("puzzle3d", "") if scenario == "puzzle3d-catalog" else "",
                        "SEMIO_STORED_MESH_PUZZLE3D": consumer_origins.get("puzzle3d", "") if scenario in {"stored-mesh-catalog", "placed-brep-puzzle"} else "",
                        "SEMIO_STORED_MESH_PUZZLE5D": consumer_origins.get("puzzle5d", "") if scenario in {"stored-mesh-catalog", "placed-brep-puzzle"} else "",
                    },
                ).returncode
                if status != 0:
                    failed.append({"scenario": scenario, "status": status})
                    continue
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
        "failedScenarios": failed,
        "puzzleReceiptSha256": consumer_digests.get("puzzle5d"),
        "puzzle2dReceiptSha256": consumer_digests.get("puzzle2d"),
        "puzzle3dReceiptSha256": consumer_digests.get("puzzle3d"),
        "measurements": [str(path) for _, path in measurements],
        "instrumented": bool(os.environ.get("SEMIO_DIAGNOSE_AUTHORED_PICKER_ASSET")) or ("startup-layout" in scenarios and os.environ.get("SEMIO_STARTUP_BORDER_DIAGNOSTICS") == "1"),
    }), flush=True)
    if failed:
        raise SystemExit(1)


if __name__ == "__main__":
    main()

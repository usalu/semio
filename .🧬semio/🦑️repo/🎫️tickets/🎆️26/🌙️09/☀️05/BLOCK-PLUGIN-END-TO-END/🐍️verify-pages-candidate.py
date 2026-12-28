"""🧪️ Serve an exact Pages candidate for the real local browser smoke test."""

import argparse
from functools import partial
from hashlib import sha256
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
import json
import os
from pathlib import Path
import subprocess
from threading import Thread
from uuid import uuid4


SCENARIOS = {
    "site": "🧪️pages-smoke.ts",
    "pick": "🧪️pages-pick.ts",
    "linked-grip": "🧪️pages-linked-grip.ts",
    "canvas-pan": "🧪️pages-canvas-pan.ts",
    "history": "🧪️pages-edit-history.ts",
    "persistence": "🧪️pages-persistence.ts",
    "inspection": "🧪️pages-inspection.ts",
    "roles": "🧪️pages-roles.ts",
    "folder-tabs": "🧪️pages-folder-tabs.ts",
    "mesh": "🧪️mesh-picker-smoke.ts",
    "performance": "🧪️pages-performance.ts",
    "interaction-performance": "🧪️pages-interaction-performance.ts",
    "visual": "🧪️pages-world-visual.ts",
}


class PageRequests(SimpleHTTPRequestHandler):
    """🗒️ Keep the transcript focused on failed requests and browser checks."""

    protocol_version = "HTTP/1.1"

    def log_request(self, code="-", size="-"):
        if isinstance(code, int) and code >= 400:
            super().log_request(code, size)


def main():
    """🌐️ Run browser smokes against the selected candidate, pinned by its publisher receipt."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("candidate", type=Path)
    parser.add_argument("--channel", default="chrome")
    parser.add_argument("--scenario", action="append", choices=SCENARIOS, help="Smoke to run. Repeat this option for multiple scenarios. The default is site.")
    arguments = parser.parse_args()
    candidate = arguments.candidate.resolve(strict=True)
    diagnostics = Path(__file__).parent / "🗑️generated" / "browser-failures" / uuid4().hex
    metrics = Path(__file__).parent / "🗑️generated" / "browser-performance" / f"{uuid4().hex}.json"
    if metrics.resolve().is_relative_to(candidate):
        raise ValueError("Browser measurements must be outside the candidate")
    if diagnostics.resolve().is_relative_to(candidate):
        raise ValueError("Browser diagnostics must be outside the candidate")
    receipt = candidate / ".semio-site.json"
    old_digest = sha256(receipt.read_bytes()).hexdigest()
    scenarios = arguments.scenario or ["site"]
    if arguments.channel in {"firefox", "webkit"} and any(scenario != "site" for scenario in scenarios):
        parser.error("Firefox and WebKit currently support only the site scenario")
    smoke_scripts = [
        Path(__file__).with_name(SCENARIOS[name]).resolve(strict=True) for name in scenarios
    ]

    handler = partial(PageRequests, directory=str(candidate))
    with ThreadingHTTPServer(("127.0.0.1", 0), handler) as server:
        server_thread = Thread(target=server.serve_forever, daemon=True)
        server_thread.start()
        origin = f"http://127.0.0.1:{server.server_port}/"
        print(f"Testing Pages candidate at {origin}", flush=True)
        try:
            for smoke in smoke_scripts:
                subprocess.run(
                    ["repo", "tools", "exec", "--light", "bun", "--", str(smoke), origin, arguments.channel],
                    check=True,
                    env={**os.environ, "SEMIO_BROWSER_DIAGNOSTICS": str(diagnostics), "SEMIO_BROWSER_METRICS": str(metrics)},
                )
        finally:
            server.shutdown()
            server_thread.join()

    if sha256(receipt.read_bytes()).hexdigest() != old_digest:
        raise RuntimeError("The publisher receipt changed during the browser smoke")
    if metrics.exists() and any(name in scenarios for name in ("performance", "interaction-performance")):
        report = json.loads(metrics.read_text())
        report["candidate"] = str(candidate)
        report["receiptSha256"] = old_digest
        metrics.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({
        "candidate": str(candidate),
        "receiptSha256": old_digest,
        "channel": arguments.channel,
        "scenarios": scenarios,
        "instrumented": bool(os.environ.get("SEMIO_DIAGNOSE_AUTHORED_PICKER_ASSET")),
    }))


if __name__ == "__main__":
    main()

"""🚦 Run the complete Pages acceptance suite within one repo capacity reservation."""
import argparse
import os
from pathlib import Path
import runpy
import subprocess
from threading import Thread

HERE = Path(__file__).resolve().parent
SITE = HERE.parent
BROWSER_SUITES = ("acceptance", "shell", "touch", "stdio-activation", "gpx")
SUITES = (*BROWSER_SUITES, "offline")


def verify(directory, output, channel, offline_port, suites=None):
    selected = set(suites or SUITES)
    smoke = runpy.run_path(str(HERE / "release-smoke.py"))
    smoke["check_site"](directory, require_stdio=True, expected_channel=channel)
    output.mkdir(parents=True, exist_ok=True)
    env = {**os.environ, "SEMIO_VERIFY_STDIO": "1"}
    env.pop("ONLY", None)
    node = ["repo", "tools", "exec", "--light", "node", "--"]
    failure = []
    browser_suites = [suite for suite in BROWSER_SUITES if suite in selected]
    if browser_suites:
        pages = runpy.run_path(str(SITE / "serve.py"))
        with pages["create_server"](directory, 0) as server:
            listener = Thread(target=server.serve_forever)
            listener.start()
            origin = f"http://127.0.0.1:{server.server_port}"
            try:
                for suite in browser_suites:
                    screenshots = output / suite
                    screenshots.mkdir(exist_ok=True)
                    print(f"Running {suite}", flush=True)
                    command = ([*node, str(SITE / "dxf-map.mjs"), f"http://localhost:{server.server_port}", "gpx"]
                               if suite == "gpx" else [*node, str(HERE / f"{suite}.mjs"), origin, str(screenshots)])
                    code = subprocess.run(
                        command,
                        env=env, check=False,
                    ).returncode
                    if code:
                        failure.append(f"{suite} ({code})")
            finally:
                server.shutdown()
                listener.join()
    if "offline" in selected:
        print("Running offline reopen", flush=True)
        code = subprocess.run(
            [*node, str(SITE / "offline.mjs"), str(directory), "both",
             str(output / "offline"), "40", "chromium", str(offline_port), "network"],
            env=env, check=False,
        ).returncode
        if code:
            failure.append(f"offline reopen ({code})")
    if failure:
        raise SystemExit("Pages verification failed for " + ", ".join(failure))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--channel", type=int, required=True)
    parser.add_argument("--offline-port", type=int, default=7482)
    parser.add_argument("--suite", action="append", choices=SUITES, help="Run only selected suites; repeat for more than one")
    args = parser.parse_args()
    if not 1024 <= args.offline_port < 65535:
        parser.error("--offline-port and the following port must be usable TCP ports")
    verify(args.directory.resolve(), args.output.resolve(), args.channel, args.offline_port, args.suite)

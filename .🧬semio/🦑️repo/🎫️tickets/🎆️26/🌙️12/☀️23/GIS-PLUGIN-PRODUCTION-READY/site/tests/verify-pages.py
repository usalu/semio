"""🚦 Run the complete Pages acceptance suite within one repo capacity reservation."""
import argparse
import os
from pathlib import Path
import runpy
import subprocess
from threading import Thread

HERE = Path(__file__).resolve().parent
SITE = HERE.parent


def verify(directory, output, channel, offline_port):
    smoke = runpy.run_path(str(HERE / "release-smoke.py"))
    smoke["check_site"](directory, require_stdio=True, expected_channel=channel)
    output.mkdir(parents=True, exist_ok=True)
    env = {**os.environ, "SEMIO_VERIFY_STDIO": "1"}
    env.pop("ONLY", None)
    node = ["repo", "tools", "exec", "--light", "node", "--"]
    failure = []
    pages = runpy.run_path(str(SITE / "serve.py"))
    with pages["create_server"](directory, 0) as server:
        listener = Thread(target=server.serve_forever)
        listener.start()
        origin = f"http://127.0.0.1:{server.server_port}"
        try:
            for suite in ("acceptance", "shell", "touch"):
                screenshots = output / suite
                screenshots.mkdir(exist_ok=True)
                print(f"Running {suite}", flush=True)
                code = subprocess.run(
                    [*node, str(HERE / f"{suite}.mjs"), origin, str(screenshots)],
                    env=env,
                    check=False,
                ).returncode
                if code:
                    failure.append(f"{suite} ({code})")
        finally:
            server.shutdown()
            listener.join()
    print("Running offline reopen", flush=True)
    code = subprocess.run(
        [
            *node, str(SITE / "offline.mjs"), str(directory), "both",
            str(output / "offline"), "40", "chromium", str(offline_port), "network",
        ],
        env=env,
        check=False,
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
    args = parser.parse_args()
    if not 1024 <= args.offline_port < 65535:
        parser.error("--offline-port and the following port must be usable TCP ports")
    verify(args.directory.resolve(), args.output.resolve(), args.channel, args.offline_port)

"""🌐 Verify that the normal CAD launcher serves the digest-checked existing activation."""

import argparse
import os
import signal
import socket
import subprocess
import time
import urllib.error
import urllib.request
from pathlib import Path


TICKET = Path(__file__).resolve().parent
GENERATED = TICKET / "🗑️generated"
ROOT = TICKET.parents[6]
TARGET = "@semio-tech/framework-os-dev:dev-cad-react-prototype"


def stop(process):
    if process.poll() is not None:
        return
    if os.name == "nt":
        process.send_signal(signal.CTRL_BREAK_EVENT)
    else:
        os.killpg(process.pid, signal.SIGTERM)
    try:
        process.wait(timeout=15)
    except subprocess.TimeoutExpired:
        if os.name == "nt":
            process.kill()
        else:
            os.killpg(process.pid, signal.SIGKILL)
        process.wait()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("digest")
    parser.add_argument("--startup-seconds", type=int, default=360)
    args = parser.parse_args()
    with socket.socket() as listener:
        listener.bind(("127.0.0.1", 0))
        port = listener.getsockname()[1]
    url = f"http://127.0.0.1:{port}/"
    environment = {**os.environ, "S_LOCAL_ONLY": "1", "S_OS_PORT": str(port), "SEMIO_LANGUAGE": "en"}
    group = {"creationflags": subprocess.CREATE_NEW_PROCESS_GROUP} if os.name == "nt" else {"start_new_session": True}
    path = GENERATED / "canonical-cad-start.log"
    with path.open("w") as log:
        process = subprocess.Popen(["repo", "run", TARGET, "--exclude-dependencies"], cwd=ROOT, env=environment, stdout=log, stderr=subprocess.STDOUT, **group)
        try:
            deadline = time.monotonic() + args.startup_seconds
            while time.monotonic() < deadline:
                code = process.poll()
                if code is not None:
                    print(f"Canonical CAD launcher exited before HTTP readiness ({code})", file=log, flush=True)
                    return code or 2
                if "serving cad for agent" in path.read_text(errors="replace"):
                    try:
                        with urllib.request.urlopen(url, timeout=2) as response:
                            if response.status == 200:
                                break
                    except (TimeoutError, urllib.error.URLError):
                        pass
                time.sleep(2)
            else:
                print(f"Canonical CAD launcher did not serve HTTP within {args.startup_seconds} seconds", file=log, flush=True)
                return 124
            transpiled = GENERATED / "native-stage/📐️cad/transpiled"
            result = subprocess.run([
                "repo", "tools", "exec", "--light", "bun", "--", str(TICKET / "verify-served-cad.ts"), url, args.digest, str(transpiled),
            ], cwd=ROOT, env=environment, stdout=log, stderr=subprocess.STDOUT, timeout=240)
            print(f"Canonical CAD digest check exit {result.returncode}", file=log, flush=True)
            return result.returncode
        finally:
            stop(process)


if __name__ == "__main__":
    raise SystemExit(main())

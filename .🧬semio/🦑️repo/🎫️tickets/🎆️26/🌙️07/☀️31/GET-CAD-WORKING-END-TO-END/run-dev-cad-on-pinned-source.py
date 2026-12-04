"""🚀 Run Dev CAD after earlier owners release the graph and snapshot."""
import json
import os
from pathlib import Path
import socket
import subprocess
import time

from watch_priority_owners import alive, parse_watch_args

TICKET = Path(__file__).resolve().parent
ROOT = TICKET.parents[6]
COMMAND = ["repo", "run", "@semio-tech/framework-os-dev:dev-cad-react-prototype", "--lang=en"]


def main():
    args = parse_watch_args()
    output = TICKET / "🗑️generated" / f"dev-cad-{args.label}.log"
    with output.open("x", encoding="utf-8", buffering=1) as log:
        log.write(f"Owner PID {os.getpid()}; awaiting {args.wait_pid}\n")
        stop = time.monotonic() + 28_800
        while any(alive(pid) for pid in args.wait_pid):
            if time.monotonic() >= stop:
                log.write("Earlier owners did not retire before the deadline.\n")
                return 124
            time.sleep(5)
        with socket.socket() as connection:
            connection.settimeout(1)
            if connection.connect_ex(("127.0.0.1", 6020)) == 0:
                log.write("Port 6020 is already serving.\n")
                return 2
        if any(os.environ.get(name) for name in ("SEMIO_SOURCE_SNAPSHOT", "SEMIO_SCRIPT_PROCESS_INVOCATION")):
            log.write("An original Dev CAD launch requires its own snapshot invocation.\n")
            return 2
        environment = {**os.environ, "S_LOCAL_ONLY": "1", "S_OS_PORT": "6020",
                       "SEMIO_SOURCE_SNAPSHOT_MODE": "digest", "SEMIO_SOURCE_SNAPSHOT_FRESH": "1"}
        log.write("Starting " + json.dumps(COMMAND) + " with a required digest snapshot.\n")
        result = subprocess.run(COMMAND, cwd=ROOT, env=environment, stdout=log, stderr=subprocess.STDOUT)
        log.write(f"Dev CAD exited {result.returncode}.\n")
        return result.returncode


if __name__ == "__main__":
    raise SystemExit(main())

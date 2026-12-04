"""🛰️ Verify readiness of an existing Dev CAD launcher through its process lifetime."""
import argparse
import json
import re
import runpy
from pathlib import Path
from types import SimpleNamespace

from watch_priority_owners import confirmed_alive, positive_pid

TICKET = Path(__file__).resolve().parent
OUT = TICKET / "🗑️generated"
URL = "http://127.0.0.1:6020/"
COMMAND = ["repo", "run", "@semio-tech/framework-os-dev:dev-cad-react-prototype", "--lang=en"]


def wait_owned_http(wrapper, launcher, label, log):
    """🔏️ Check the owned launch and follow its serving marker until it answers HTTP."""
    source = OUT / f"dev-cad-{label}.log"
    with source.open(encoding="utf-8") as file:
        header, command = file.readline().strip(), file.readline().strip()
    if not (header.startswith(f"Owner PID {wrapper}; awaiting [")
            and command == "Starting " + json.dumps(COMMAND) + " with a required digest snapshot."):
        raise ValueError("The launch log does not belong to the requested wrapper and CAD task")

    def poll():
        return None if confirmed_alive(wrapper) and confirmed_alive(launcher) else 2

    smoke = runpy.run_path(str(TICKET / "smoke-canonical-cad.py"))
    exit_code = smoke["wait_launcher"](SimpleNamespace(poll=poll), source, URL, float("inf"), log)
    return 2 if exit_code == 0 and poll() is not None else exit_code


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--wrapper", required=True, type=positive_pid)
    parser.add_argument("--launcher", required=True, type=positive_pid)
    parser.add_argument("--label", required=True)
    args = parser.parse_args()
    if args.wrapper == args.launcher or not re.fullmatch(r"[a-z0-9]+(?:-[a-z0-9]+)*", args.label) or len(args.label) > 32:
        parser.error("Provide distinct launch owners and a bounded evidence label.")
    with (OUT / f"dev-cad-{args.label}-http-lifetime.log").open("x", encoding="utf-8", buffering=1) as log:
        print(f"Watching Dev CAD wrapper {args.wrapper} and launcher {args.launcher}.", file=log)
        code = wait_owned_http(args.wrapper, args.launcher, args.label, log)
        print(json.dumps({"launcher":args.launcher, "wrapper":args.wrapper, "port":6020,
                          "servingMarkerAndHttp200":code == 0, "exit":code}), file=log)
        return code


if __name__ == "__main__":
    raise SystemExit(main())

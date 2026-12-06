"""Qualify one source-bound release against the public planner and interface clients."""
import argparse
import json
from pathlib import Path
import subprocess
import sys

from release_subject import identify


def run(ticket, name, *arguments):
    command = [sys.executable, ticket / name, *arguments]
    with subprocess.Popen(command, stdout=subprocess.PIPE, text=True) as process:
        first = process.stdout.readline()
        print(first, end="", flush=True)
        for line in process.stdout:
            print(line, end="", flush=True)
        if process.wait():
            raise subprocess.CalledProcessError(process.returncode, command)
    return Path(first.rstrip("\n"))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("repo", type=Path)
    parser.add_argument("candidate", type=Path)
    parser.add_argument("snapshot", type=Path)
    parser.add_argument("--origin", type=Path, help="Checkout that issued the selected release")
    for option in ("physical-fixtures", "bun", "node", "python"):
        parser.add_argument("--" + option, type=Path)
    args = parser.parse_args()
    ticket = Path(__file__).resolve().parent
    root = args.origin.resolve() if args.origin else next(p for p in ticket.parents if (p / "Cargo.toml").is_file())
    snapshot = json.loads((args.snapshot / ".snapshot.json").read_bytes())
    if Path(snapshot["origin"]) != root:
        raise ValueError("Selected source snapshot belongs to another workspace")
    binary = run(ticket, "stage-release-acceptance.py", args.candidate)
    subject = identify(binary)
    if subject["sourceDigest"] != snapshot["digest"]:
        raise ValueError("Published candidate and selected source snapshot differ")
    planner = run(ticket, "verify-frozen-control-plane.py", binary, args.snapshot, root) / "result.json"
    interface_options = []
    for option in ("physical-fixtures", "bun", "node", "python"):
        value = getattr(args, option.replace("-", "_"))
        if value is not None:
            interface_options.extend(("--" + option, value.resolve(strict=True)))
    interfaces = run(ticket, "verify-control-interfaces.py", args.repo, binary, root, args.snapshot, *interface_options) / "result.json"
    for report in (planner, interfaces):
        result = json.loads(report.read_bytes())
        if result["subject"] != subject or result["finalSubject"] != subject:
            raise ValueError("Verification evidence belongs to another release")
    print(json.dumps({"subject":subject, "interfaces":str(interfaces), "planner":str(planner)}), flush=True)


if __name__ == "__main__":
    main()

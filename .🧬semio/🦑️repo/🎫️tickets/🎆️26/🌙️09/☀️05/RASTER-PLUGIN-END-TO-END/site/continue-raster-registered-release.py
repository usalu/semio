"""🚦 Continue a registered Raster descriptor into the exact verified Pages handoff."""

import argparse
import json
from pathlib import Path
import re
import subprocess
import time

TICKET = Path(__file__).parent.parent
GENERATED = TICKET / "🗑️generated"
SNAPSHOT = re.compile(r"^\[snapshot\] source root (.+) digest ([a-f0-9]{64})$")
RUN_START = re.compile(r"^Run (\S+): output and log ")
IDLE_SECONDS = 30 * 60


def held_cut(log):
    """🧊️ Confirm the exact held checkout emitted by the registered descriptor owner."""
    deadline = time.monotonic() + IDLE_SECONDS
    owner = None
    with log.open(encoding="utf-8", errors="replace") as source:
        while time.monotonic() < deadline:
            position = source.tell()
            line = source.readline()
            if not line.endswith("\n"):
                source.seek(position)
                time.sleep(2)
                continue
            deadline = time.monotonic() + IDLE_SECONDS
            if owner is None and (start := RUN_START.match(line)):
                owner = start[1]
            if match := SNAPSHOT.fullmatch(line.rstrip("\n")):
                try:
                    held = Path(match[1]).resolve(strict=True)
                    issued = json.loads((held / ".snapshot.json").read_text(encoding="utf-8"))
                except (OSError, ValueError) as error:
                    raise SystemExit(f"The issued Raster cut is unavailable: {match[1]}") from error
                if issued.get("digest") != match[2]:
                    raise SystemExit("Managed Raster source notice differs from the held receipt")
                return held, match[2]
            if line.startswith("[script] {"):
                event = json.loads(line.removeprefix("[script] "))
                if (event.get("owner"), event.get("command"), event.get("stage")) == (
                    "workspace-root", "dev", "failed"
                ):
                    raise SystemExit("The registered descriptor stopped before issuing a held cut")
            if re.fullmatch(r"Cancelled \(SIG(?:INT|TERM)\); leases released\.", line.rstrip("\n")):
                raise SystemExit("The registered descriptor was cancelled before issuing a held cut")
            if owner and re.match(rf"^Run {re.escape(owner)} ended with exit code ", line):
                raise SystemExit("The registered descriptor ended before issuing a held cut")
    raise SystemExit("The managed descriptor did not provide new evidence in the inactivity window")


def repo_python(script, *args, stdout=None):
    """🪛️ Invoke the existing proof step through the repository tool door."""
    subprocess.run(
        ["repo", "tools", "exec", "--light", "python", "--", str(TICKET / "site" / script), *map(str, args)],
        stdout=stdout, stderr=subprocess.STDOUT if stdout is not None else None, check=True,
    )


def main():
    """📦️ Publish only the already verified managed release and run its mounted acceptance."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("descriptor_log", type=Path)
    parser.add_argument("cache", type=Path)
    parser.add_argument("checkout", type=Path)
    parser.add_argument("label")
    parser.add_argument("--frontend-root", type=Path)
    parser.add_argument("--frontend-digest")

    selection = parser.add_mutually_exclusive_group()
    selection.add_argument("--read-cut", action="store_true")
    selection.add_argument("--held-digest", help=argparse.SUPPRESS)
    args = parser.parse_args()
    if not re.fullmatch(r"[a-z0-9-]{1,28}", args.label):
        raise SystemExit("Require a short lowercase proof label")

    if bool(args.frontend_root) != bool(args.frontend_digest) or (args.frontend_digest and not re.fullmatch(r"[a-f0-9]{64}", args.frontend_digest)):
        raise SystemExit("Require the frontend root and complete source digest together")
    frontend = [str(args.frontend_root.resolve(strict=True)), args.frontend_digest] if args.frontend_root else []
    held, cut = held_cut(args.descriptor_log)
    print(f"Registered Raster release cut {cut} at {held}", flush=True)
    if args.read_cut:
        return
    if args.held_digest is None:
        subprocess.run(
            ["repo", "tools", "exec", "--light", "bun", "--",
             str(TICKET / "site/hold-raster-release-cut.ts"), str(held), cut,
             str(args.descriptor_log), str(args.cache), str(args.checkout), args.label, *frontend],
            check=True,
        )
        return
    if args.held_digest != cut:
        raise SystemExit("The retained Raster source differs from the descriptor run")
    site_log = GENERATED / f"raster-browser-proof-{args.label}.log"
    with site_log.open("x", encoding="utf-8") as output:
        print(f"Watching official private site evidence in {site_log}", flush=True)
        options = [f"--frontend-root={frontend[0]}", f"--frontend-digest={frontend[1]}"] if frontend else []
        repo_python("prepare-raster-browser-proof.py", args.descriptor_log, held, args.cache, cut, args.label, *options, stdout=output)
    receipt = json.loads((args.cache / "modules/🖨️raster/🧾️receipt.json").read_text(encoding="utf-8"))
    stamp = GENERATED / f"raster-interface-{args.label}.json"
    repo_python("finish-verified-c07-pages.py", site_log, stamp, held, args.cache, args.checkout, cut, receipt["wasmSha256"], *frontend)


if __name__ == "__main__":
    main()

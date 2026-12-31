"""🚦️ Continue a Pages build after the descriptor command finishes successfully."""

import argparse
import json
import os
from pathlib import Path
import re
import subprocess
import time


def completed(log):
    """🔎️ Match the release report and its terminal event in order."""
    if not log.is_file():
        return False
    with log.open("rb") as stream:
        stream.seek(max(0, log.stat().st_size - 65536))
        rows = stream.read().decode("utf-8", errors="replace").splitlines()
    report = False
    for row in rows:
        if re.fullmatch(r"components describe: 2 component\(s\) described from release bytes; report .+", row):
            report = True
        if not row.startswith("[script] "):
            continue
        try:
            event = json.loads(row[len("[script] "):])
        except json.JSONDecodeError:
            continue
        if event == {"owner": "workspace-root", "command": "dev", "stage": "loading"}:
            report = False
        if report and event == {"owner": "workspace-root", "command": "dev", "stage": "complete"}:
            return rows[-1] == row
    return False


def describe(ticket, workspace, log):
    """🏗️ Runs one canonical descriptor producer into a new log and returns its exit status."""
    environment = {
        **os.environ,
        "SEMIO_LANGUAGE": "en",
        "SEMIO_WORKSPACE_ROOT": str(workspace),
        "SEMIO_HOST_CAPACITY_PRIORITY": "interactive",
    }
    try:
        output = log.open("x", encoding="utf-8")
    except FileExistsError as error:
        raise SystemExit(f"Descriptor log already exists: {log}") from error
    with output:
        subprocess.run(
            ["repo", "tools", "exec", "--light", "bun", "--",
             ticket / "verify-store-replay-closure.ts", "--descriptors-only"],
            cwd=workspace, env=environment, check=True,
        )
        print(f"Building release descriptors into {log}", flush=True)
        return subprocess.run(
            ["repo", "./📜️script.ts", "dev", "browser-describe", "stdio-mesh", "stdio"],
            cwd=workspace, env=environment, stdout=output, stderr=subprocess.STDOUT,
        ).returncode


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("log", type=Path)
    parser.add_argument("--seconds", type=int, default=1800)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--check", action="store_true")
    mode.add_argument("--describe", action="store_true", help="Run the descriptor producer into a new log before continuing")
    parser.add_argument("--checkout", type=Path)
    args = parser.parse_args()
    log = args.log.resolve()
    ticket = Path(__file__).resolve().parent
    workspace = next(parent.parent for parent in ticket.parents if parent.name == ".🧬semio")
    if args.describe:
        producer_status = describe(ticket, workspace, log)
        if producer_status:
            return producer_status
    deadline = time.monotonic() + args.seconds
    while not completed(log):
        remaining = deadline - time.monotonic()
        if args.check or remaining <= 0:
            print("Release descriptor completion is pending.", flush=True)
            return 3
        time.sleep(min(30, remaining))
    print("Release descriptor completion verified.", flush=True)
    if args.check:
        return 0
    environment = {**os.environ, "SEMIO_GLTF_DESCRIPTOR_LOG": str(log)}
    result = subprocess.call(["zsh", ticket / "build-candidate.sh"], env=environment)
    if result or args.checkout is None:
        return result

    generated = ticket / "🗑️generated"
    digest = (generated / "verified-release.sha256").read_text().strip()
    if not re.fullmatch(r"[a-f0-9]{64}", digest):
        raise SystemExit("Pages smoke verification did not provide a receipt digest.")
    checkout = args.checkout.resolve(strict=True)
    site = "./🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📜️script.ts"
    promote = ["repo", site, "promote", "--candidate", generated / "c",
               "--receipt-sha256", digest, "--destination", checkout]
    subprocess.run([*promote, "--dry-run"], cwd=workspace, check=True)
    subprocess.run([
        "repo", "tools", "exec", "--light", "python3", "--", ticket / "verify-component-output.py",
        ".cache/b/p/m/browser/release/modules", "--descriptor-log", log,
        "--candidate", generated / "c", "--workspace", workspace,
    ], cwd=workspace, check=True)
    subprocess.run(promote, cwd=workspace, check=True)
    return subprocess.call(["repo", "tools", "exec", "--light", "bun", "--",
                            ticket / "pages-smoke.ts", checkout], cwd=workspace)


if __name__ == "__main__":
    raise SystemExit(main())

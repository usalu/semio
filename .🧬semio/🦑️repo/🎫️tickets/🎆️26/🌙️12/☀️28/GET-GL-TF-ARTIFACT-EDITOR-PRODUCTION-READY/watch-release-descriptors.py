"""🚦️ Continue a Pages build after the descriptor command finishes successfully."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import runpy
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


def native_candidate(log):
    """🧾️ Extract a completed glTF candidate and the native cores witnessed by its owner."""
    rows = log.read_text(encoding="utf-8").splitlines()
    complete = '[script] {"owner":"workspace-root","command":"dev","stage":"complete"}'
    while rows and re.fullmatch(r"Run [a-zA-Z0-9-]+ ended with exit code 0: .+", rows[-1]):
        rows.pop()
    if not rows or rows[-1] != complete:
        raise SystemExit("Native Pages release did not complete.")
    prefix = "Local site stdio-gltf: "
    positions = [index for index, row in enumerate(rows) if row.startswith(prefix)]
    if len(positions) != 1 or positions[0] == 0:
        raise SystemExit("One native Pages publication is required.")
    at = positions[0]
    value = json.loads(rows[at - 1])
    path = Path(value["path"])
    digest = value["receiptSha256"]
    if (value.get("version") != 1 or value.get("variant") != "stdio-gltf"
            or value.get("owner") != "os-dev:local-site-candidate:stdio-gltf:react"
            or not re.fullmatch(r"[a-f0-9]{64}", digest)
            or not path.is_absolute() or path.name != "candidate" or path.parent.name != digest
            or rows[at] != prefix + str(path)):
        raise SystemExit("Invalid native Pages candidate identity.")
    cores, plugins = {}, set()
    for core in value["nativeCores"]:
        plugin, directory, file = (core[key] for key in ("pluginId", "directory", "file"))
        if any(not isinstance(part, str) or part in ("", ".", "..") or "/" in part or chr(92) in part
               for part in (plugin, directory, file)):
            raise SystemExit("Invalid native component core path.")
        name = f"🔌️plugin-modules/{directory}/{file}"
        size, sha = core["bytes"], core["sha256"]
        if (name in cores or not re.search(r"\.core(?:\d+)?\.wasm$", file)
                or type(size) is not int or size < 8 or not re.fullmatch(r"[a-f0-9]{64}", sha)):
            raise SystemExit("Invalid native component core evidence.")
        cores[name] = {"bytes": size, "sha256": sha}
        plugins.add(plugin)
    if not {"stdio", "stdio-mesh"}.issubset(plugins):
        raise SystemExit("Native Pages release did not witness both glTF components.")
    return path.resolve(strict=True), digest, cores


def confirm_native_candidate(log, checkout, workspace, ticket):
    """🔬️ Independently verify the native packed bytes before and after the full candidate smoke."""
    candidate, digest, cores = native_candidate(log)
    verify = runpy.run_path(str(ticket / "verify-component-output.py"))["verify_packed_cores"]

    def recheck():
        """🔗 Pin the decoded components and exact publication receipt."""
        with (candidate / ".semio-site.json").open("rb") as stream:
            if hashlib.file_digest(stream, "sha256").hexdigest() != digest:
                raise SystemExit("Native candidate changed from its reported Pages receipt.")
        verify(candidate, cores)

    recheck()
    subprocess.run([
        "repo", "capacity", "run", "--operation=test-file", "--",
        "repo", "tools", "exec", "--light", "bun", "--", ticket / "pages-smoke.ts", candidate,
    ], cwd=workspace, check=True)
    observed = (ticket / "🗑️generated" / "verified-release.sha256").read_text().strip()
    if digest != observed:
        raise SystemExit("Native candidate and browser verification receipts differ.")
    if checkout is None:
        return 0
    return promote_candidate(workspace, ticket, candidate, digest, checkout, recheck)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("log", type=Path)
    parser.add_argument("--seconds", type=int, default=1800)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--check", action="store_true")
    mode.add_argument("--native-site", action="store_true", help="Verify and promote a completed held Pages candidate")
    mode.add_argument("--describe", action="store_true", help="Run the descriptor producer into a new log before continuing")
    parser.add_argument("--checkout", type=Path)
    args = parser.parse_args()
    log = args.log.resolve()
    ticket = Path(__file__).resolve().parent
    workspace = next(parent.parent for parent in ticket.parents if parent.name == ".🧬semio")
    if args.native_site:
        return confirm_native_candidate(log, args.checkout, workspace, ticket)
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
    def recheck():
        """📜️ Verify the ordinary candidate against the frozen and working native sources."""
        subprocess.run([
            "repo", "tools", "exec", "--light", "python3", "--", ticket / "verify-component-output.py",
            ".cache/b/p/m/browser/release/modules", "--descriptor-log", log,
            "--candidate", generated / "c", "--workspace", workspace,
        ], cwd=workspace, check=True)

    return promote_candidate(workspace, ticket, generated / "c", digest, args.checkout, recheck)


def promote_candidate(workspace, ticket, candidate, digest, checkout, recheck):
    """🚢️ Install the exact verified Pages receipt and smoke the checkout."""
    checkout = checkout.resolve(strict=True)
    site = "./🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📜️script.ts"
    receipt = checkout / ".semio-site.json"
    try:
        with receipt.open("rb") as stream:
            destination_receipt = hashlib.file_digest(stream, "sha256").hexdigest()
    except FileNotFoundError:
        destination_receipt = "absent"
    promote = ["repo", site, "promote", "--candidate", candidate,
               "--receipt-sha256", digest, "--destination", checkout,
               "--expected-destination-receipt", destination_receipt]
    subprocess.run([*promote, "--dry-run"], cwd=workspace, check=True)
    recheck()
    subprocess.run(promote, cwd=workspace, check=True)
    return subprocess.call([
        "repo", "capacity", "run", "--operation=test-file", "--",
        "repo", "tools", "exec", "--light", "bun", "--", ticket / "pages-smoke.ts", checkout,
    ], cwd=workspace)


if __name__ == "__main__":
    raise SystemExit(main())

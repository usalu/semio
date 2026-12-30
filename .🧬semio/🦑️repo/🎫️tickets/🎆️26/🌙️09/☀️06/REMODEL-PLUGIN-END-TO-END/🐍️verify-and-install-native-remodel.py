"""🚚️ Verify and install the receipt printed by the governed Remodel build."""
import json
import os
import re
import stat
import subprocess
import sys
import time
from pathlib import Path


SHA = re.compile(r"[a-f0-9]{64}")
CORE = "semio_hub_remodel_component.core.wasm"
OWNER = "os-dev:local-site-candidate:remodel:react"


def release_attempt_logs(ticket, attempt):
    """🗂️ Locate the producer and verifier records of one bounded release attempt."""
    logs = ticket / "🗑️generated" / "28"
    if attempt is None:
        return logs
    if not re.fullmatch(r"[a-z0-9][a-z0-9-]{0,31}", attempt):
        raise ValueError("A portable release attempt name is required")
    return logs / attempt


def release_record(output):
    """🔏️ Select the single native receipt, site path, and independent Remodel core."""
    receipts = []
    destinations = []
    for line in output.splitlines():
        if line.startswith("Local site remodel: "):
            destinations.append(line.removeprefix("Local site remodel: "))
        if not line.startswith("{"):
            continue
        try:
            row = json.loads(line)
        except json.JSONDecodeError:
            continue
        if isinstance(row, dict) and row.get("owner") == OWNER:
            receipts.append(row)
    if len(receipts) != 1 or len(destinations) != 1:
        raise ValueError("One native Remodel release receipt required")
    row = receipts[0]
    digest = row.get("receiptSha256")
    path = row.get("path")
    if type(row.get("version")) is not int or row["version"] != 1 or row.get("variant") != "remodel" or path != destinations[0] or \
       not isinstance(path, str) or not Path(path).is_absolute() or not isinstance(digest, str) or not SHA.fullmatch(digest):
        raise ValueError("Invalid native Remodel release receipt")
    cores = row.get("nativeCores")
    if not isinstance(cores, list):
        raise ValueError("Authenticated native browser cores required")
    selected = [core for core in cores if isinstance(core, dict) and core.get("pluginId") == "remodel" and core.get("file") == CORE]
    if len(selected) != 1:
        raise ValueError("One authenticated native Remodel core required")
    core = selected[0]
    core_path, core_digest, core_size = core.get("path"), core.get("sha256"), core.get("bytes")
    if not isinstance(core_path, str) or not Path(core_path).is_absolute() or Path(core_path).name != CORE or \
       not isinstance(core_digest, str) or not SHA.fullmatch(core_digest) or type(core_size) is not int or core_size <= 0:
        raise ValueError("Invalid independent Remodel core observation")
    return Path(path), digest, Path(core_path), core_digest, core_size


def await_owner(watcher_log, pid):
    """⏳ Wait for the identified owned command to reach a terminal result."""
    deadline = time.monotonic() + 8 * 60 * 60
    while time.monotonic() < deadline:
        lines = watcher_log.read_text(encoding="utf-8", errors="replace").splitlines()
        finished = [line for line in lines if line.startswith("Native browser-site owner exited ")]
        if finished:
            if finished != ["Native browser-site owner exited 0"]:
                raise RuntimeError(finished[-1])
            return
        try:
            if os.name == "posix":
                os.kill(pid, 0)
        except ProcessLookupError as error:
            terminal = watcher_log.read_text(encoding="utf-8", errors="replace").splitlines()[-1:]
            if terminal == ["Native browser-site owner exited 0"]:
                return
            raise RuntimeError("The native owner ended before recording a successful result") from error
        time.sleep(8)
    raise TimeoutError("The governed native release did not record a terminal result")


def verify_and_install(ticket, source_log, pages, log=None):
    """📦️ Publish to the local Pages checkout only after the actual browser and dry-run gates."""
    candidate, receipt, path, digest, size = release_record(source_log.read_text(encoding="utf-8", errors="replace"))
    observed = path.lstat()
    if not stat.S_ISREG(observed.st_mode) or observed.st_size != size:
        raise ValueError("The authenticated Remodel core extent changed")
    environment = dict(os.environ, SEMIO_REMODEL_EXPECTED_CORE_SHA256=digest)
    tool = ["repo", "tools", "exec", "--light", "bun", "--"]
    generated = (ticket / "🗑️generated").resolve(strict=True)
    if log is None:
        log = generated / "28" / "governed-authored-browser-verification.log"
    print(f"Verifying authored candidate {candidate}. Browser log {log}", flush=True)
    with log.open("xb") as output:
        subprocess.run(tool + [str(ticket / "📜️verify-remodel-local-site.mjs"), str(candidate), receipt, str(path)],
                       stdout=output, stderr=subprocess.STDOUT, env=environment, check=True)
    marker = "VERIFICATION_OUTPUT "
    witnesses = [line.removeprefix(marker) for line in log.read_text(encoding="utf-8", errors="replace").splitlines() if line.startswith(marker)]
    if len(witnesses) != 1:
        raise ValueError("One authored browser verification output required")
    witness = Path(witnesses[0]).resolve(strict=True)
    if not witness.is_relative_to(generated) or not (witness / "browser-journeys-passed.json").is_file():
        raise ValueError("Complete authored browser verification required")
    command = tool + [str(ticket / "📜️install-remodel-local-site.ts"), str(candidate), receipt, str(witness), str(pages)]
    subprocess.run(command + ["--dry-run"], env=environment, check=True)
    subprocess.run(command, env=environment, check=True)


if __name__ == "__main__":
    ticket = Path(__file__).resolve().parent
    logs = release_attempt_logs(ticket, os.environ.get("SEMIO_REMODEL_ATTEMPT"))
    await_owner(logs / "native-browser-site-watch.log", int(sys.argv[1]))
    verify_and_install(ticket, logs / "governed-native-browser-site.log", Path(sys.argv[2]).resolve(strict=True),
                       logs / "governed-authored-browser-verification.log")

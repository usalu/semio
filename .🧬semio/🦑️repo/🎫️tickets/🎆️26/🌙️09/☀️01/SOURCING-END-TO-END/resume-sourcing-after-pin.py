from pathlib import Path
import hashlib
import json
import os
import subprocess
import sys
import time

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
workspace = Path.cwd()
url = "http://127.0.0.1:58785/"
replay = generated / "sourcing-managed-component-pin-replay"
activation = generated / "sourcing-activation-after-descriptor-publication"
browser = generated / "sourcing-browser-after-descriptor-publication"
journeys = generated / "functional-journeys-after-descriptor-publication"
archive = generated / "sourcing-refresh-first-scope-rejection"
renderer_pid = "63030"
replay_pid = "66972"
replay_birth = 'Sat Dec  5 23:30:32 2026'
command = ["repo", "capacity", "run", "--memory=1536", "--cpu=1", "--",
           "repo", "tools", "exec", "--light", "bun", "--"]
env = dict(os.environ, SOURCING_URL=url, SOURCING_ACTIVATION_ACTION="refresh",
           SEMIO_OFFLOAD="never", CARGO_BUILD_JOBS="1", SEMIO_COMPILER_PARALLELISM="1")


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def verify_publication():
    products = workspace / ".cache/b/p/m"
    canonical = products / "browser/prototype/tools/descriptor-emitter/darwin"
    files = ("semio-plugin-describe", "compilation/receipt.json", "compilation/index.json")
    digests = [digest(canonical / name) for name in files]
    key = hashlib.sha256(json.dumps([1, "prototype", "darwin", *digests], separators=(",", ":")).encode()).hexdigest()
    pin = products / "ep/darwin" / key
    marker = json.loads((pin / ".semio-artifact.json").read_text())
    if not set(files).issubset(marker["files"]) or [digest(pin / name) for name in files] != digests:
        raise RuntimeError("Managed component did not leave the exact emitter pin")
    print("Verified emitter pin", key, flush=True)


def await_replay():
    if replay.with_suffix(".pid").read_text().strip() != replay_pid:
        raise RuntimeError("Registered replay owner changed")
    receipt = replay.with_suffix(".exit")
    missing = 0
    while True:
        if receipt.is_file():
            status = int(receipt.read_text())
            if status:
                raise RuntimeError(f"Registered component replay ended with {status}")
            return
        owner = subprocess.run(["ps", "-p", replay_pid, "-o", "lstart="],
                               capture_output=True, text=True, timeout=5).stdout.strip()
        if owner == replay_birth:
            missing = 0
        else:
            missing += 1
            if missing >= 3:
                raise RuntimeError("Registered replay exited without a terminal receipt")
        time.sleep(5)


def run_checked(arguments, output, receipt, errors=None, environment=env):
    with output.open("xb") as stdout:
        if errors is None:
            code = subprocess.run(arguments, env=environment, stdin=subprocess.DEVNULL,
                                  stdout=stdout, stderr=subprocess.STDOUT).returncode
        else:
            with errors.open("xb") as stderr:
                code = subprocess.run(arguments, env=environment, stdin=subprocess.DEVNULL,
                                      stdout=stdout, stderr=stderr).returncode
    with receipt.open("x") as status:
        status.write(f"{code}\n")
    return code


def main():
    await_replay()
    verify_publication()
    listener = subprocess.run(["ps", "-ww", "-p", renderer_pid, "-o", "stat=,command="],
                              capture_output=True, check=True, text=True).stdout.strip()
    if not listener or listener.startswith("Z") or "vite" not in listener:
        raise RuntimeError("Original Sourcing listener no longer serves")
    if activation.with_suffix(".exit").read_text().strip() != "1":
        raise RuntimeError("Previous activation terminal receipt changed")
    if "Artifact scope and accepted publications failed" not in activation.with_suffix(".log").read_text():
        raise RuntimeError("Previous activation rejection changed")
    if any(browser.with_suffix(ext).exists() for ext in (".json", ".log", ".exit")) or journeys.exists():
        raise RuntimeError("Acceptance output already exists")
    archive.mkdir()
    for extension in (".log", ".exit"):
        path = activation.with_suffix(extension)
        path.rename(archive / path.name)
    code = run_checked(command + [str(ticket / "activate-current-sourcing.ts")],
                       activation.with_suffix(".log"), activation.with_suffix(".exit"))
    if code:
        return code
    code = run_checked(command + [str(ticket / "check-sourcing-browser-retry.ts")],
                       browser.with_suffix(".json"), browser.with_suffix(".exit"), browser.with_suffix(".log"))
    if code:
        return code
    journeys.mkdir()
    suite_env = dict(env, LANGS="en de", JOURNEY_OUTPUT=str(journeys / "results"))
    return run_checked(["/bin/sh", str(ticket / "run-all-journeys.sh")],
                       journeys / "runner.log", journeys / "runner.exit", environment=suite_env)


if __name__ == "__main__":
    with (generated / "sourcing-resume-after-pin.lock").open("x"):
        result = 1
        try:
            result = main()
        finally:
            with (generated / "sourcing-resume-after-pin.exit").open("x") as receipt:
                receipt.write(f"{result}\n")
    sys.exit(result)

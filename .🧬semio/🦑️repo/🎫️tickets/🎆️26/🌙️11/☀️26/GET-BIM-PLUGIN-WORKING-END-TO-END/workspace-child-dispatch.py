"""🧭️ Verify a real registered playground workspace child without starting a publisher."""
import argparse
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import secrets
import subprocess
import sys
import threading

LIMIT = 65536

def capture(command, env, timeout):
    child = subprocess.Popen(command, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, env=env)
    data = bytearray()
    overflow = []
    def drain():
        while True:
            chunk = child.stdout.read(4096)
            if not chunk:
                break
            if len(data) + len(chunk) > LIMIT:
                overflow.append(True)
                child.kill()
                break
            data.extend(chunk)
    worker = threading.Thread(target=drain, daemon=True)
    worker.start()
    try:
        code = child.wait(timeout=timeout)
    except subprocess.TimeoutExpired:
        child.kill()
        child.wait()
        raise ValueError("Workspace proof child timed out")
    finally:
        worker.join(timeout=5)
    if worker.is_alive() or overflow or code != 0:
        raise ValueError("Workspace proof child failed or exceeded its output bound")
    return data.decode("utf8")

def record(output, kind):
    values = []
    for line in output.splitlines():
        try:
            value = json.loads(line)
        except ValueError:
            continue
        if isinstance(value, dict) and (value.get("state") == kind or value.get("kind") == kind):
            values.append(value)
    if len(values) != 1:
        raise ValueError("Expected exactly one " + kind + " record")
    return values[0]

def child_record(output, nonce, executable):
    value = record(output, "workspace-materializer-child")
    if value != {"version": 1, "kind": "workspace-materializer-child", "nonce": nonce, "toolRepo": executable, "sourceMaterializer": executable}:
        raise ValueError("Workspace child projection differs from verified frontend")
    return value

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--dispatch", action="store_true")
    parser.add_argument("--source-digest", required=True)
    parser.add_argument("--frontend-run", required=True)
    parser.add_argument("--workspace", type=Path, default=Path.cwd())
    parser.add_argument("--install-root", type=Path, default=Path.home() / ".local/share/semio/repo")
    args = parser.parse_args()
    if not args.dispatch:
        print(json.dumps({"state": "not-dispatched"}))
        return 3
    raise ValueError("Dispatch disabled until owned descendant cancellation is verified")
    proof_file = Path(__file__).with_name("browser-no-launch-preflight.py")
    spec = importlib.util.spec_from_file_location("browser_no_launch", proof_file)
    preflight = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(preflight)
    verified = preflight.frontend_proof(args.workspace, args.install_root, args.frontend_run, args.source_digest)
    pointer_file = args.install_root / "current.json"
    pointer = pointer_file.read_bytes()
    executable = Path(verified["binary"])
    digest = verified["sha256"]
    environment = dict(os.environ)
    for key in ("SEMIO_TOOL_REPO", "SEMIO_NATIVE_SOURCE_MATERIALIZER", "SEMIO_BROWSER_PROJECTION_CHALLENGE"):
        environment.pop(key, None)
    environment["SEMIO_REPO_SELF_REINSTALL"] = "off"
    nonce = secrets.token_hex(32)
    environment["SEMIO_BROWSER_PROJECTION_CHALLENGE"] = nonce
    output = capture([str(executable), "capacity", "run", "--memory=768", "--cpu=1", "--jobs=1", "--", str(executable), "dev", "projection"], environment, 60)
    observed = child_record(output, nonce, str(executable))
    if pointer_file.read_bytes() != pointer:
        raise ValueError("Frontend selection changed during proof")
    with executable.open("rb") as binary:
        if hashlib.file_digest(binary,"sha256").hexdigest() != digest:
            raise ValueError("Frontend bytes changed during proof")
    print(json.dumps({"state":"workspace-materializer-verified", "frontendSha256":digest, "source":args.source_digest, "toolRepo":observed["toolRepo"], "sourceMaterializer":observed["sourceMaterializer"], "producerSha256":hashlib.sha256(Path(__file__).read_bytes()).hexdigest()}))
    return 0

if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (OSError, ValueError, KeyError, subprocess.SubprocessError) as error:
        print(json.dumps({"state":"workspace-materializer-refused", "reason":str(error)}), file=sys.stderr)
        raise SystemExit(2)

"""🦊️ Mount the exact Process publication after its native archive evidence arrives."""
import argparse
import json
import os
from pathlib import Path
import re
import signal
import socket
import subprocess
import sys
import time
from urllib.error import URLError
from urllib.request import ProxyHandler, build_opener

from browser_group_phase import grouped_phase_receipt

TICKET = Path(__file__).resolve().parent
ROOT = TICKET.parents[6]
GENERATED = TICKET / "🗑️generated"
CONFIG = ROOT / "✏️s/🧑‍💻dev/🎭️variants/🏭️process/🏗️builder/🌐️vite/🟦️.ts"


def optional_text(path):
    try:
        return path.read_text(encoding="utf-8").strip()
    except FileNotFoundError:
        return ""


def prerequisites(generated, candidate, native):
    publication = generated / f"{candidate}.status"
    published = optional_text(publication)
    if not published:
        if not optional_text(generated / f"{candidate}-controller.status"):
            return None
        published = optional_text(publication)
    if published != "published status=0":
        raise ValueError(f"{candidate} did not publish both components")
    native_dir = generated / native
    native_status = optional_text(native_dir / "status")
    if not native_status:
        return None
    if native_status != "complete status=0":
        raise ValueError(f"{native} did not complete successfully: {native_status}")
    body = optional_text(native_dir / "viewer.json")
    if not body:
        raise ValueError(f"{native} ended without a Viewer result")
    row = json.loads(body)
    if row["exit"] != 0 or row["missing"] or row.get("archivePreflightExit") != 0:
        raise ValueError(f"{native} did not pass the Viewer laws and archive preflight")
    for count in (200, 250):
        for suffix in ("semio-archive", "json"):
            path = native_dir / "archives" / f"process-copy-{count}.{suffix}"
            if not path.stat().st_size:
                raise ValueError(f"Empty Viewer fixture {path}")
    identities = {name: optional_text(generated / f"{candidate}-{name.lower()}-identity.value")
                  for name in ("PROCESS", "ROBOTIC")}
    if not all(re.fullmatch(r"[a-f0-9]{64} [a-f0-9]{64}", identity) for identity in identities.values()):
        raise ValueError(f"{candidate} is missing exact component identities")
    return identities


def group_prerequisite(generated, group, group_phase=False, owner=None):
    if group_phase:
        receipt = grouped_phase_receipt(generated / f"{group}-group.status",
                                        generated / f"{owner}-controller.status" if owner else None)
        return True if receipt else None
    status = optional_text(generated / f"{group}-controller.status")
    if not status:
        return None
    if status not in ("complete status=0", "grouped-firefox status=1"):
        raise ValueError(f"{group} did not establish browser prerequisites: {status}")
    return True


def wait_for_prerequisites(candidate, native, seconds, after_group=None, group_phase=False):
    deadline = time.monotonic() + seconds
    while time.monotonic() < deadline:
        result = prerequisites(GENERATED, candidate, native)
        group_ready = group_prerequisite(GENERATED, after_group, group_phase, candidate) if after_group else True
        if result is not None and group_ready:
            return result
        time.sleep(10)
    raise TimeoutError("Process component or Viewer archive results are still pending")


def preview_port():
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        return sock.getsockname()[1]


def wait_for_preview(process, url, seconds):
    deadline = time.monotonic() + seconds
    http = build_opener(ProxyHandler({}))
    while time.monotonic() < deadline:
        if process.poll() is not None:
            raise RuntimeError(f"Owned preview exited {process.returncode}")
        try:
            with http.open(url, timeout=3) as response:
                if response.status == 200:
                    return
        except (URLError, TimeoutError):
            pass
        time.sleep(2)
    raise TimeoutError("Owned Process preview did not start")


def cancel(_signal, _frame):
    raise KeyboardInterrupt


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("candidate")
    parser.add_argument("native")
    parser.add_argument("tag")
    parser.add_argument("--wait-seconds", type=int, default=28800)
    parser.add_argument("--expect-cancel", action="store_true")
    parser.add_argument("--after-group")
    parser.add_argument("--group-phase", action="store_true")
    args = parser.parse_args()
    if args.group_phase and not args.after_group:
        parser.error("--group-phase requires --after-group")
    if args.wait_seconds <= 0 or not all(re.fullmatch(r"[a-zA-Z0-9][a-zA-Z0-9._-]*", value) for value in (args.candidate, args.native, args.tag, *([args.after_group] if args.after_group is not None else []))):
        parser.error("Use a positive wait and portable run tags")
    signal.signal(signal.SIGTERM, cancel)
    tag = args.tag
    with (GENERATED / f"{tag}-controller.claim").open("x", encoding="utf-8") as claim:
        claim.write(f"{os.getpid()}\n")
    phase, result = "prerequisites", 1
    try:
        identities = wait_for_prerequisites(args.candidate, args.native, args.wait_seconds, args.after_group, args.group_phase)
        phase = "preview"
        port = str(preview_port())
        url = f"http://127.0.0.1:{port}/"
        env = os.environ | {
            "SEMIO_LANGUAGE": "en", "SEMIO_PLUGIN": "process3d", "SEMIO_RENDERER": "react",
            "SEMIO_BUILD_MODE": "prototype", "VITE_SEMIO_PLUGIN": "process3d",
            "VITE_SEMIO_RENDERER": "react", "S_OS_PORT": port, "PROCESS_URL": url, "V": tag,
            "SEMIO_VITE_CACHE_DIRECTORY": str(ROOT / ".cache/b/p/m/vite/state" / f"{tag}-preview"),
            **{f"EXPECTED_{name}_IDENTITY": digest for name, digest in identities.items()},
        }
        if args.after_group:
            env["PROCESS_ACCEPTANCE_SOURCE_TAG"] = args.candidate
        bun = subprocess.check_output(["repo", "tools", "exec", "--light", "bun", "--", "-p", "process.execPath"],
                                      cwd=ROOT, env=env, text=True).strip()
        argv = ["repo", "capacity", "run", "--memory=1200", "--cpu=1", "--", bun, "node_modules/vite/bin/vite.js",
                "--mode", "prototype", "--config", str(CONFIG), "--configLoader", "native",
                "--host", "127.0.0.1", "--port", port, "--strictPort"]
        with (GENERATED / f"{tag}-preview.log").open("xb") as preview_log, subprocess.Popen(
            argv, cwd=ROOT, env=env, stdout=preview_log, stderr=subprocess.STDOUT
        ) as preview:
            try:
                wait_for_preview(preview, url, 1800)
                if args.after_group:
                    phase = "activation-verification"
                    subprocess.run(["repo", "tools", "exec", "--light", "bun", "--",
                                    str(TICKET / "activate-published-process.ts"), "--verify"],
                                   cwd=ROOT, env=env, check=True)
                phase = "mounted"
                env["BIDI_PORT"] = str(preview_port())
                subprocess.run([sys.executable, str(TICKET / "run-viewer-copy-size-acceptance.py"),
                                str(GENERATED / args.native / "archives"),
                                *(["--expect-cancel"] if args.expect_cancel else [])], cwd=ROOT, env=env, check=True)
                phase, result = "complete", 0
            finally:
                if preview.poll() is None:
                    preview.terminate()
                    try:
                        preview.wait(timeout=45)
                    except subprocess.TimeoutExpired:
                        preview.kill()
                        preview.wait()
    finally:
        (GENERATED / f"{tag}-controller.status").write_text(f"{phase} status={result}\n", encoding="utf-8")


if __name__ == "__main__":
    main()

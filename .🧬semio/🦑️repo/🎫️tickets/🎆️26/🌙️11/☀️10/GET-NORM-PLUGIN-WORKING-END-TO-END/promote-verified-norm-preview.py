import hashlib
import json
import os
import signal
import subprocess
import sys
import time
import urllib.request
from pathlib import Path

TICKET = Path(__file__).resolve().parent
ROOT = TICKET.parents[6]
GENERATED = TICKET / "🗑️generated"
ACTIVE = GENERATED / "norm-live-preview.json"
ORIGIN = "http://127.0.0.1:6033"


def deliveries(output):
    rows = (json.loads(line) for line in output.splitlines() if line.startswith("{"))
    return sorted((row for row in rows if row.get("componentDigest")), key=lambda row: row["component"])


def reachable():
    try:
        with urllib.request.urlopen(ORIGIN, timeout=1) as response:
            return response.status == 200
    except OSError:
        return False


def verify_live(spec, label):
    env = dict(os.environ, NORM_PLAY_REPLAY_PROFILE=spec["profile"],
               PLAYWRIGHT_BASE_URL=ORIGIN, PLAY_COMPONENT_RUN_NAME=label)
    selected = ["en1992", "en1994"] if spec["cohort"] == "structural" else []
    result = subprocess.run(
        ["repo", "tools", "exec", "--light", "bun", "--",
         str(TICKET / "verify-play-components.mjs"), "delivery", *selected],
        cwd=ROOT, env=env, capture_output=True, text=True, timeout=180, check=False,
    )
    (GENERATED / (label + ".log")).write_text(result.stdout + result.stderr)
    if result.returncode or deliveries(result.stdout) != spec["deliveries"]:
        raise RuntimeError(f"Port 6033 delivery differs from the verified cohort. See {label}.log")


def verify_published(spec):
    store = ROOT / ".cache/b/p/m/browser" / spec["profile"] / "modules"
    for row in spec["deliveries"]:
        matches = [p for p in store.iterdir() if p.name.endswith(row["component"])]
        if len(matches) != 1:
            raise RuntimeError(f"Expected one published module for {row['component']}")
        for name, expected in row["served"].items():
            if Path(name).name != name or name in (".", ".."):
                raise RuntimeError("Invalid browser artifact name")
            with (matches[0] / name).open("rb") as artifact:
                if hashlib.file_digest(artifact, "sha256").hexdigest() != expected:
                    raise RuntimeError(f"Publication changed for {row['component']} and {name}")


def stop(pid):
    command = subprocess.run(["ps", "-p", str(pid), "-o", "command="], capture_output=True, text=True, check=True).stdout
    if os.getpgid(pid) != pid or str(TICKET / "serve-play-native.ts") not in command:
        raise RuntimeError(f"PID {pid} is not the owned preview launch group")
    os.killpg(pid, signal.SIGTERM)
    for _ in range(40):
        try:
            os.getpgid(pid)
        except ProcessLookupError:
            if not reachable():
                return
        time.sleep(1)
    raise RuntimeError("The launch group did not release port 6033")


def start(spec, label):
    env = dict(os.environ, SEMIO_TECH_PLAY_SCOPE="standards", SEMIO_TECH_PLAY_PORT="6033",
               SEMIO_OFFLOAD="never", NORM_PLAY_REPLAY_SOURCE=spec["source"],
               NORM_PLAY_REPLAY_PROFILE=spec["profile"], NORM_PLAY_REPLAY_COHORT=spec["cohort"])
    with (GENERATED / (label + "-server.log")).open("xb") as output:
        child = subprocess.Popen(
            ["repo", "capacity", "run", "--memory=768", "--cpu=1", "--",
             "repo", str(TICKET / "serve-play-native.ts")],
            cwd=ROOT, env=env, stdin=subprocess.DEVNULL, stdout=output,
            stderr=subprocess.STDOUT, start_new_session=True,
        )
    try:
        for _ in range(180):
            if child.poll() is not None:
                raise RuntimeError(f"Preview launch exited {child.returncode}")
            if reachable():
                verify_live(spec, label + "-delivery")
                active = dict(spec, pid=child.pid)
                temporary = ACTIVE.with_name(f"{ACTIVE.name}.{os.getpid()}")
                temporary.write_text(json.dumps(active) + "\n")
                temporary.replace(ACTIVE)
                return child.pid
            time.sleep(1)
        raise RuntimeError("Preview launch did not reach HTTP 200")
    except BaseException:
        if child.poll() is None:
            os.killpg(child.pid, signal.SIGTERM)
            child.wait(timeout=45)
        raise


def initial_preview():
    prefix = "codex-dec4-structural-authority-preview-release"
    proof = "codex-dec4-structural-authority-dedup"
    rows = deliveries((GENERATED / (proof + ".log")).read_text())
    coordinator = (GENERATED / (proof + "-coordinator.log")).read_text().splitlines()
    marker = "Authenticating the scoped Play replay against "
    sources = [Path(line[len(marker):]).resolve() for line in coordinator if line.startswith(marker)]
    if (len(rows) != 1 or rows[0]["component"] != "norm-eurocode-structural" or len(sources) != 1
            or sources[0].parent != ROOT / ".cache/s" or not sources[0].is_dir()):
        raise RuntimeError("The initial Structural delivery proof is missing")
    return dict(source=str(sources[0]), cohort="structural", profile="release",
                pid=int((GENERATED / (prefix + ".pid")).read_text()), deliveries=rows)


def main():
    run, profile, source, digest, *coordinator = sys.argv[1:]
    evidence = subprocess.check_output(
        ["repo", str(TICKET / "verify-norm-promotion-evidence.mjs"), run,
         profile, source, digest, *coordinator], cwd=ROOT, text=True, timeout=30,
    )
    candidate = json.loads(evidence)
    candidate["deliveries"].sort(key=lambda row: row["component"])
    candidate["cohort"] = "full"
    previous = json.loads(ACTIVE.read_text()) if ACTIVE.exists() else initial_preview()
    label = "norm-live-" + hashlib.sha256(run.encode()).hexdigest()[:16]
    verify_published(candidate)
    verify_published(previous)
    verify_live(previous, label + "-before")
    stop(previous["pid"])
    try:
        print(f"Verified full {profile} preview PID {start(candidate, label)} on {ORIGIN}", flush=True)
    except BaseException as failure:
        print(f"Full preview failed. Restoring the verified previous cohort: {failure}", file=sys.stderr, flush=True)
        print(f"Restored verified preview PID {start(previous, label + '-restore')} on {ORIGIN}", flush=True)
        raise


if __name__ == "__main__":
    main()

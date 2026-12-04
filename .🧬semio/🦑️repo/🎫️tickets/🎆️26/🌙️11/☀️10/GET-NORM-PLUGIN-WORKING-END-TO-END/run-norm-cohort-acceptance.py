import os
import re
import subprocess
import sys
import time
from pathlib import Path

TICKET, SCOPED_RUN, RUN = Path(sys.argv[1]), sys.argv[2], sys.argv[3]
MODE = sys.argv[4] if len(sys.argv) > 4 else "complete"
if MODE not in ("complete", "prototype-models", "prototype-browser"):
    sys.exit("Unknown Norm cohort acceptance phase")
ROOT = Path.cwd()
LOGS = TICKET / "🗑️generated"
COMPONENTS = ["norm", "norm-energy", "norm-eurocode", "norm-eurocode-materials", "norm-eurocode-structural"]
STANDARDS = "din4108 din16798 din18599 en1990 en1991 en1992 en1993 en1994 en1995 en1996 en1997 en1998 en1999 iso16757 vdi3805".split()
ENVIRONMENT = dict(
    os.environ,
    SEMIO_OFFLOAD="never",
    SEMIO_UNIT_CACHE_REMOTE="off",
    SEMIO_COMPILER_PARALLELISM="1",
    NATIVE_EXEC_TARGET="workspace:components",
)
ENTRY = ["repo", str(TICKET / "native-exec.ts"), str(ROOT), "./📜️script.ts", "components"]


def scoped_checkout():
    log = LOGS / (SCOPED_RUN + "-coordinator.log")
    pid = int((LOGS / (SCOPED_RUN + ".pid")).read_text())
    while True:
        evidence = log.read_text(errors="replace")
        result = re.search(r"^\[verification\] scoped Structural Play replay exit=(\d+)$", evidence, re.M)
        if result:
            if result[1] != "0":
                sys.exit("Scoped Play replay exited " + result[1])
            break
        try:
            os.kill(pid, 0)
        except ProcessLookupError:
            sys.exit("Scoped Play replay stopped before a passing verdict")
        time.sleep(10)
    source = re.search(r"^Authenticating the scoped Play replay against (.+)$", evidence, re.M)
    if source is None:
        sys.exit("No managed checkout in the passing scoped replay")
    checkout = Path(source[1]).resolve()
    if checkout.parent != (ROOT / ".cache/s").resolve() or not checkout.is_dir():
        sys.exit("Full acceptance requires the scoped replay's retained checkout")
    return checkout


def run(phase, arguments, environment):
    log = LOGS / (RUN + "-" + phase + ".log")
    print("Starting", phase, "from", checkout, flush=True)
    with log.open("xb") as output:
        status = subprocess.run(arguments, env=environment, stdin=subprocess.DEVNULL,
                                stdout=output, stderr=subprocess.STDOUT).returncode
        output.write(f"\n[verification] {phase} exit={status}\n".encode())
    print(phase, "exit", status, flush=True)
    return status, log


def require(result):
    status, _ = result
    if status != 0:
        sys.exit(status)


def build(phase, profile, facet, minimum_gib, components):
    arguments = [
        "repo", "capacity", "run", "--memory=4096", "--cpu=1", "--",
        *ENTRY, "describe", *components, "--profile", profile, "--facet", facet,
        "--snapshot-root", str(checkout), "--minimum-lane-free", str(minimum_gib * 1024**3),
    ]
    return run(phase, arguments, dict(ENVIRONMENT, SEMIO_BUILD_MODE=profile))


def lane_capacity_refused(log):
    with log.open("rb") as stream:
        stream.seek(max(0, log.stat().st_size - 256 * 1024))
        output = stream.read().decode(errors="replace")
    return re.search(r"Compiler lane \S+ has \d+ MiB free and requires \d+ MiB", output) is not None


def wait_for_prestarted_lean(run_name):
    if re.fullmatch(r"[a-z0-9-]{1,72}", run_name) is None:
        sys.exit("A finite prestarted release run name is required")
    log = LOGS / (run_name + ".log")
    while True:
        evidence = log.read_text(errors="replace")
        result = re.search(r"^\[verification\] (?:component batch|release-lean) exit=(\d+)$", evidence, re.M)
        if result is not None:
            break
        try:
            pid = int((LOGS / (run_name + ".pid")).read_text())
            os.kill(pid, 0)
        except (FileNotFoundError, ProcessLookupError):
            sys.exit("Prestarted release ended without a recorded verdict")
        time.sleep(10)
    if result[1] == "0":
        expected = f"[snapshot] source root {checkout} digest "
        if not any(line.startswith(expected) for line in evidence.splitlines()):
            sys.exit("The prestarted release did not attest the scoped checkout")
        return True
    if not lane_capacity_refused(log):
        sys.exit(int(result[1]))
    return False


def build_cohort(phase, profile, facet, minimum_gib, components, prestarted=None):
    if prestarted is not None:
        if wait_for_prestarted_lean(prestarted):
            return
    else:
        status, log = build(phase, profile, facet, minimum_gib, list(components))
        if status == 0:
            return
        if not lane_capacity_refused(log):
            sys.exit(status)
    print("The combined lane could not meet its measured free-space floor. "
          "Trying the same source one component at a time.", flush=True)
    for name, minimum in components.items():
        require(build(phase + "-" + name, profile, facet, minimum, [name]))


def verify_browser_cohort(profile):
    require(run(
        "full-play",
        ["repo", str(TICKET / "verify-norm-replay-workflow.ts"), str(checkout), "browser", *STANDARDS],
        dict(ENVIRONMENT, NORM_PLAY_REPLAY_PROFILE=profile, NORM_PLAY_REPLAY_COHORT="full",
             NORM_PLAY_REPLAY_JOINT="1", NORM_PLAY_REPLAY_LOG=RUN + "-full-play"),
    ))


def prototype_models_confirmed(name):
    if re.fullmatch(r"[a-z0-9-]{1,72}", name) is None:
        sys.exit("A finite prototype model run name is required")
    evidence = (LOGS / (name + "-coordinator.log")).read_text(errors="replace").splitlines()
    if f"Authenticating the prototype model pass against {checkout}" not in evidence:
        sys.exit("The prototype model run did not attest the scoped checkout")
    if "[verification] Norm prototype models exit=0" not in evidence:
        sys.exit("The prototype model run has no passing verdict")


checkout = scoped_checkout()
lean = {"norm": 12, "norm-eurocode": 12, "norm-eurocode-materials": 8}
prototype = {**lean, "norm-energy": 19, "norm-eurocode-structural": 20}
if MODE in ("prototype-models", "prototype-browser"):
    print("Authenticating the prototype model pass against", checkout, flush=True)
    if MODE == "prototype-browser":
        build_cohort("prototype-browser", "prototype", "browser", 26, prototype)
        print("[verification] Norm prototype models exit=0", flush=True)
        verify_browser_cohort("prototype")
        print("[verification] Norm prototype browser exit=0", flush=True)
    else:
        build_cohort("prototype-models", "prototype", "model", 26, prototype)
        print("[verification] Norm prototype models exit=0", flush=True)
    sys.exit(0)
build_cohort("release-lean", "release", "browser", 24, lean,
             os.environ.get("NORM_ACCEPTANCE_PRESTARTED_LEAN"))
require(build("release-energy", "release", "browser", 19, ["norm-energy"]))
verify_browser_cohort("release")
prebuilt_prototype = os.environ.get("NORM_ACCEPTANCE_PREBUILT_PROTOTYPE")
if prebuilt_prototype is None:
    build_cohort("prototype-models", "prototype", "model", 26, prototype)
else:
    prototype_models_confirmed(prebuilt_prototype)
require(run(
    "profile-independence",
    ["repo", "capacity", "run", "--memory=2048", "--cpu=1", "--", *ENTRY,
     "profile-independence", *COMPONENTS, "--snapshot-root", str(checkout)],
    dict(ENVIRONMENT, SEMIO_BUILD_MODE="release"),
))
print("[verification] full Norm cohort acceptance exit=0", flush=True)

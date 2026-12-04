import os
import re
import signal
import subprocess
import sys
from pathlib import Path

TICKET = Path(__file__).parent
OUTPUT = TICKET / "🗑️generated"
RUN = sys.argv[1]
if re.fullmatch(r"[a-z0-9-]{1,60}", RUN) is None:
    sys.exit("A finite native verification run name is required")
TESTS = (
    ("decoder", ("semio-framework-value-native-owned",), ()),
    ("framework", ("semio-plugin-window-config-original",), ("original_window_authority_capture_preserves_native_read_and_cancels_partial_addresses",)),
    ("results", ("semio-s-plugin-norm-results-config",), ("results_target_follows_the_shared_roster_contract",)),
)
REQUESTED = set(sys.argv[2:])
if REQUESTED - {label for label, _, _ in TESTS}:
    sys.exit("Unknown native verification phase")
ENVIRONMENT = dict(os.environ, SEMIO_OFFLOAD="never", SEMIO_UNIT_CACHE_REMOTE="off", SEMIO_COMPILER_PARALLELISM="1")

def run_test(label, packages, test_filters):
    log = OUTPUT / f"{RUN}-{label}.log"
    selection = [argument for package in packages for argument in ("-p", package)]
    arguments = [
        "repo", "cargo", "--store=shared", "--configuration=prototype", "--parallelism=1", "--",
        "test", *selection, "--lib", *test_filters, "--", "--nocapture",
    ]
    with log.open("xb") as output:
        child = subprocess.Popen(arguments, env=ENVIRONMENT, stdin=subprocess.DEVNULL,
                                 stdout=output, stderr=subprocess.STDOUT, start_new_session=True)
        print(f"Started {label} pid={child.pid}", flush=True)
        try:
            code = child.wait(timeout=1200)
        except subprocess.TimeoutExpired:
            child.send_signal(signal.SIGTERM)
            code = 124
            child.wait(timeout=30)
        output.write(f"\n[verification] {label} exit={code}\n".encode())
    return code

verdict = 0
for label, packages, test_filters in TESTS:
    if REQUESTED and label not in REQUESTED:
        continue
    verdict = run_test(label, packages, test_filters)
    print(label, "exit", verdict, flush=True)
    if verdict:
        break
print(f"[verification] focused window authority native exit={verdict}", flush=True)
sys.exit(verdict)

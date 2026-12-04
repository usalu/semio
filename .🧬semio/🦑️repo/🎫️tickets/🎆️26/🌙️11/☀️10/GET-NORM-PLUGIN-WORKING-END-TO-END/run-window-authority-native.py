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
    ("decoder", ("semio-framework-value-native-owned",), ("--lib",), ()),
    ("framework", ("semio-plugin-window-config-original",), ("--lib",), ("original_capture::tests::",)),
    ("results", ("semio-s-plugin-norm-results-config",), ("--lib",), ("results_target_follows_the_shared_roster_contract",)),
    ("en1992", ("semio-s-artifact-norm-en1992-editor",), ("--test", "integration"), ("outliner_selection_declares_the_same_results_target_as_publication",)),
)
REQUESTED = set(sys.argv[2:])
if REQUESTED - {label for label, _, _, _ in TESTS}:
    sys.exit("Unknown native verification phase")
ENVIRONMENT = dict(os.environ, SEMIO_OFFLOAD="never", SEMIO_COMPILER_PARALLELISM="1")

def run_test(label, packages, suite, test_filters):
    log = OUTPUT / f"{RUN}-{label}.log"
    selection = [argument for package in packages for argument in ("-p", package)]
    arguments = [
        "repo", "cargo", "--store=shared", "--configuration=prototype", "--parallelism=1", "--",
        "test", *selection, *suite, *test_filters, "--", "--nocapture",
    ]
    with log.open("xb") as output:
        child = subprocess.Popen(arguments, env=ENVIRONMENT, stdin=subprocess.DEVNULL,
                                 stdout=output, stderr=subprocess.STDOUT, start_new_session=True)
        print(f"Started {label} pid={child.pid}", flush=True)
        cancelled = None

        def cancel(signum, _frame):
            nonlocal cancelled
            cancelled = signum
            if child.poll() is None:
                child.send_signal(signum)

        handlers = {sig: signal.signal(sig, cancel) for sig in (signal.SIGINT, signal.SIGTERM)}
        try:
            code = child.wait()
        finally:
            for sig, previous in handlers.items():
                signal.signal(sig, previous)
        if cancelled is not None:
            code = 128 + cancelled
        output.write(f"\n[verification] {label} exit={code}\n".encode())
    return code

verdict = 0
for label, packages, suite, test_filters in TESTS:
    if REQUESTED and label not in REQUESTED:
        continue
    status = run_test(label, packages, suite, test_filters)
    print(label, "exit", status, flush=True)
    if status < 0 or status in (130, 143):
        verdict = 128 - status if status < 0 else status
        break
    if status:
        verdict = status
print(f"[verification] focused window authority native exit={verdict}", flush=True)
sys.exit(verdict)

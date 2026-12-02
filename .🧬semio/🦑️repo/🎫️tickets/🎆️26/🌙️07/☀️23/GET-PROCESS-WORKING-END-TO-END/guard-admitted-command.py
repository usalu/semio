#!/usr/bin/env python3
"""🚦 Wait for admitted command termination without an unadmitted Bun supervisor."""
import os
from pathlib import Path
import signal
import subprocess
import sys

receipt = os.environ.get("SEMIO_ADMISSION_STATUS_FILE")
env = dict(os.environ)
env.pop("SEMIO_ADMISSION_STATUS_FILE", None)
code = 1
child = None
pending = None
windows = os.name == "nt"


def forward(signum, _frame):
    global pending
    if child is None:
        pending = signum
        return
    try:
        child.send_signal(signal.CTRL_BREAK_EVENT if windows and signum == signal.SIGINT else signum)
    except ProcessLookupError:
        pass


signal.signal(signal.SIGTERM, forward)
signal.signal(signal.SIGINT, forward)
try:
    child = subprocess.Popen(
        sys.argv[1:],
        env=env,
        creationflags=subprocess.CREATE_NEW_PROCESS_GROUP if windows else 0,
    )
    if pending is not None:
        forward(pending, None)
    result = child.wait()
    code = result if result >= 0 else 128 - result
except FileNotFoundError as error:
    print(error, file=sys.stderr)
    code = 127
except OSError as error:
    print(error, file=sys.stderr)
    code = 126
finally:
    if receipt:
        Path(receipt).write_text(f"{code}\n")
sys.exit(code)

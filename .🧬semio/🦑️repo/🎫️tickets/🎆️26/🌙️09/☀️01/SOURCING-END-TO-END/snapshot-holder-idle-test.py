"""🧷 Verify the Bun snapshot hold against a blocking Python signal wait."""

import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import time

ticket = Path(__file__).parent
options = json.loads((ticket / "snapshot-holder-idle-cases.json").read_text())
digest = sys.argv[1]
holder_dir = Path(sys.argv[2])
script = ticket / "hub-snapshot-hold.ts"
old_records = set(holder_dir.iterdir())
baseline = """import signal
for name in (signal.SIGINT, signal.SIGTERM):
    signal.signal(name, lambda *_: exit(0))
signal.pause()
"""

def pid_cpu(pid):
    value = subprocess.check_output(["ps", "-o", "%cpu=", "-p", str(pid)], text=True)
    return float(value.strip())

for name in options["signals"]:
    requested_signal = getattr(signal, name)
    reference = subprocess.Popen([sys.executable, "-c", baseline])
    process = subprocess.Popen(
        ["repo", "tools", "exec", "--light", "bun", "--", str(script), digest],
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        text=True,
    )
    holder = None
    try:
        until = time.monotonic() + options["signalExitSeconds"]
        while time.monotonic() < until:
            new_records = set(holder_dir.iterdir()) - old_records
            if len(new_records) == 1:
                record = new_records.pop()
                holder = int(record.name.split("-")[0])
                break
            assert process.poll() is None, process.communicate()[0]
            time.sleep(0.1)
        assert holder is not None, "managed holder never appeared"
        time.sleep(options["waitSeconds"])
        reference_cpu = pid_cpu(reference.pid)
        holder_cpu = pid_cpu(holder)
        assert max(reference_cpu, holder_cpu) <= options["maximumIdleMachineCpuPercent"], (
            reference_cpu, holder_cpu
        )
        os.kill(holder, requested_signal)
        reference.send_signal(requested_signal)
        output, _ = process.communicate(timeout=options["signalExitSeconds"])
        assert process.returncode == 0, output
        assert reference.wait(timeout=options["signalExitSeconds"]) == 0
        assert not record.exists()
        assert "Exact Hub snapshot held" in output
        print(f"{name}: holder {holder_cpu:.1f}%, reference {reference_cpu:.1f}%, clean release.")
    finally:
        if reference.poll() is None:
            reference.terminate()
            reference.wait(timeout=options["signalExitSeconds"])
        if process.poll() is None:
            if holder is not None:
                os.kill(holder, signal.SIGTERM)
            else:
                process.terminate()
            process.communicate(timeout=options["signalExitSeconds"])

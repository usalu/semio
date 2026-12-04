#!/usr/bin/env python3
"""🧭 Wait for the named hub admission, then prove History before Process progress."""
import os
from pathlib import Path
import re
import subprocess
import time

ticket = Path(__file__).resolve().parent
root = ticket.parents[6]
generated = ticket / "🗑️generated"
hub = generated / "hub-build-full-d1203-copy-plan-fix.txt"
controller = generated / "full-d1203-copy-plan-fix-controller.status"
status = generated / "history-progress-current-v2.status"
claim = generated / "history-progress-current-v2.claim"
history = generated / "history-selection-current-native-v2.log"
progress = generated / "process-progress-current-native-v2.log"
claim.write_text(str(os.getpid()) + "\n")
phase = "waiting-for-hub"
code = 1
try:
    while True:
        if hub.exists() and "[capacity] admitted command: 1 job(s), 4096 MB reserved" in hub.read_text(errors="replace"):
            break
        if controller.exists():
            break
        time.sleep(10)
    command = ["repo", "cargo", "--store=shared", "--configuration=prototype", "--parallelism=1", "--", "test", "-p", "semio-s-artifact-process-process3d-editor"]
    phase = "history"
    with history.open("x", encoding="utf-8") as out:
        first = subprocess.run(command + ["--lib", "history_selection_resolves_only_live_process_entities", "--", "--nocapture"], cwd=root, env=os.environ | {"SEMIO_LANGUAGE": "en"}, stdout=out, stderr=subprocess.STDOUT)
    (generated / "history-selection-current-native-v2.status").write_text(f"history status={first.returncode}\n")
    text = history.read_text(encoding="utf-8", errors="replace")
    if first.returncode != 0 or not re.search(r"^test (?:[\w]+::)*history_selection_resolves_only_live_process_entities \.\.\. ok$", text, re.M) or not re.search(r"^test result: ok\.\s+1 passed;\s+0 failed;", text, re.M):
        raise RuntimeError("History native prerequisite did not pass exactly once")
    phase = "progress"
    with progress.open("x", encoding="utf-8") as out:
        second = subprocess.run(command + ["--test", "process3d_operation_progress", "--", "--nocapture"], cwd=root, env=os.environ | {"SEMIO_LANGUAGE": "en"}, stdout=out, stderr=subprocess.STDOUT)
    (generated / "process-progress-current-native-v2.status").write_text(f"progress status={second.returncode}\n")
    text = progress.read_text(encoding="utf-8", errors="replace")
    code = int(second.returncode != 0 or not re.search(r"^test (?:[\w]+::)*process_workpiece_progress_exposes_exact_localized_cancellation \.\.\. ok$", text, re.M))
    phase = "complete"
finally:
    status.write_text(f"{phase} status={code}\n")
raise SystemExit(code)

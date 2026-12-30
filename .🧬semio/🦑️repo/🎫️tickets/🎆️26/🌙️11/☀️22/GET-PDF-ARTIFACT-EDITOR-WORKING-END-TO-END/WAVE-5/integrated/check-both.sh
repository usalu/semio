#!/bin/sh
# 🚀️ One command for the common check after round two has landed: sh check-both.sh. Runs check-both.py detached in a session of its own; progress in 🗑️generated/cargo/check-both.out, errors per crate and author in both-errors.txt. `sh check-both.sh plan` only prints the crates.
here="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"; out="$here/../../🗑️generated/cargo"; mkdir -p "$out"
[ "$1" = plan ] && exec python3 "$here/check-both.py" plan
python3 - "$here" "$out" <<'PY'
import subprocess, sys
here, out = sys.argv[1:3]
log = open(out + "/check-both.out", "ab")
p = subprocess.Popen(["/usr/bin/nohup", "python3", "-u", here + "/check-both.py", "run"], stdin=subprocess.DEVNULL, stdout=log, stderr=log, start_new_session=True, close_fds=True)
print("started, pid", p.pid, "progress", out + "/check-both.out")
PY

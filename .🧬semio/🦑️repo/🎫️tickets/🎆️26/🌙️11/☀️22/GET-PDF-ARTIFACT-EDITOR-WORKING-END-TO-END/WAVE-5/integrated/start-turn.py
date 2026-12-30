"""🚀️ Starts two-check.sh in a session of its own, so it lives on when the starting shell ends; output in 🗑️generated/cargo/w5-turn.out."""
import os, subprocess
HERE = os.path.dirname(os.path.abspath(__file__)); OUT = os.path.join(os.path.dirname(os.path.dirname(HERE)), "🗑️generated", "cargo")
os.makedirs(OUT, exist_ok=True)
log = open(os.path.join(OUT, "w5-turn.out"), "ab")
process = subprocess.Popen(["/usr/bin/nohup", "/bin/sh", os.path.join(HERE, "two-check.sh")], stdin=subprocess.DEVNULL, stdout=log, stderr=log, start_new_session=True, close_fds=True)
print("started, pid", process.pid, "log", log.name)

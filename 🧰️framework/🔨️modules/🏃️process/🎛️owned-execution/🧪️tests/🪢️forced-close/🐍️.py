"""🐍️ Independent oracle of the forced close (standard library only): runs the same child program with pipes, sees whether they are still open `grace` after it exited, and judges. usage: python3 -I 🐍️.py <runtime> <child> <pid file> <cases json>"""
import json, os, select, signal, subprocess, sys, time

runtime, child, pid_file, table = sys.argv[1], sys.argv[2], sys.argv[3], json.load(open(sys.argv[4], encoding="utf8"))
verdicts = []
for row in table["cases"]:
    process = subprocess.Popen([runtime, child, str(int(row["holds"])), str(row["code"]), pid_file], stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    code = process.wait()
    pending, limit = [process.stdout, process.stderr], time.monotonic() + table["graceMilliseconds"] / 1000
    while pending and time.monotonic() < limit:
        for stream in select.select(pending, [], [], 0.05)[0]:
            if not os.read(stream.fileno(), 65536):
                pending.remove(stream)
    if row["holds"]:
        os.kill(int(open(pid_file, encoding="utf8").read()), signal.SIGKILL)
    verdicts.append("fails" if code else "incomplete" if pending and row["leavesRunning"] is None else "succeeds")
print(json.dumps(verdicts))

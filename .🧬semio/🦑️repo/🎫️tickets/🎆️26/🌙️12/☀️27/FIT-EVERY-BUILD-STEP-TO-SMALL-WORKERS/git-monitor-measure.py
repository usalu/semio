"""⏱️ The git commands the repo library really uses on the checkout, three times each with and without git's file monitor, alternating; reads only (GIT_OPTIONAL_LOCKS=0), each call ends after 60 s, all of it after 10 minutes. Writes git-monitor-measure.json beside this file. Ends no process but its own git calls."""
import json, os, pathlib, socket, subprocess, time
here = pathlib.Path(__file__).resolve().parent; root = os.path.expanduser("~/Documents/semio"); env = {**os.environ, "GIT_OPTIONAL_LOCKS": "0"}
commands = [["ls-files", "-z"], ["ls-files", "-z", "-c", "-o", "--exclude-standard"], ["ls-files", "--others", "--ignored", "--exclude-standard", "--directory"], ["diff", "--name-only", "HEAD"], ["grep", "-l", "-F", "-e", "gitMonitorArgsV1", "--", "*.rs"]]
began, rows, report = time.time(), [], here / "git-monitor-measure.json"
def quiet(): return os.path.exists(os.path.expanduser("~/.local/share/semio/hub-slots/quiet"))
for turn in range(3):
    for command in commands:
        for monitor in (("true", "false") if turn % 2 == 0 else ("false", "true")):
            while quiet() and time.time() - began < 600: time.sleep(5)
            left = 600 - (time.time() - began)
            if left < 1: rows.append({"command": command, "monitor": monitor, "turn": turn, "seconds": None, "exit": "not run, 10 minutes over"}); continue
            start, load = time.time(), os.getloadavg()[0]
            try: code = subprocess.run(["git", "-C", root, "-c", "core.fsmonitor=" + monitor, *command], env=env, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, timeout=min(60, left)).returncode
            except subprocess.TimeoutExpired: code = "ended after %.0f s" % min(60, left)
            rows.append({"command": command, "monitor": monitor, "turn": turn, "seconds": round(time.time() - start, 2), "exit": code, "load": round(load, 1)})
            report.write_text(json.dumps({"host": socket.gethostname(), "at": time.strftime("%Y-%m-%d %H:%M:%S"), "rows": rows}, indent=1) + "\n")
            print(rows[-1], flush=True)

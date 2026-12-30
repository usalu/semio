"""📼 Read only: keeps every line of one worker's visible logs, which reach back only 120 lines: asks every <seconds>, writes the new ones to <file> with the name of the log. Usage, from the checkout root: python3 -I keep-log.py <worker> <file> <until HH:MM> <seconds>"""
import json, os, subprocess, sys, time

os.environ["SEMIO_REPO_SELF_REINSTALL"] = "off"
worker, path, until, pause = sys.argv[1], sys.argv[2], sys.argv[3], float(sys.argv[4])
seen = set()
while time.strftime("%H:%M") < until:
    begun = time.time()
    try:
        out = subprocess.run(["repo", "fleet", "mesh", "call", worker, "log", "--json", "--language=en"], capture_output=True, text=True, errors="replace", timeout=90).stdout
        files = json.loads(next(line for line in out.split("\n") if line.startswith("{")))["result"]["files"]
        with open(path, "a") as kept:
            for file in files:
                name = file.get("name") or file.get("path")
                for line in file.get("tail") or []:
                    if (name, line) not in seen:
                        seen.add((name, line))
                        kept.write(f"{time.strftime('%H:%M:%S')}\t{name}\t{line}\n")
    except (subprocess.TimeoutExpired, StopIteration, ValueError, KeyError) as error:
        with open(path, "a") as kept:
            kept.write(f"{time.strftime('%H:%M:%S')}\tNO ANSWER\t{type(error).__name__}\n")
    time.sleep(max(5, pause - (time.time() - begun)))

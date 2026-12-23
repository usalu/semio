"""🚦 Runs the listed test files one after another through `repo test-file`, each only while enough memory is available; one JSON line per file in the result file."""
import json, os, re, subprocess, sys, time

minimum, results = 4096, sys.argv[1]
folder = os.path.dirname(results)

def available():
    text = subprocess.run(["repo", "capacity", "status"], capture_output=True, text=True).stdout
    found = re.search(r"(\d+) MB available of", text)
    return int(found.group(1)) if found else 0

for index, path in enumerate(sys.argv[2:]):
    if not os.path.isfile(path):
        row = {"file": path, "status": "absent"}
    else:
        waited = time.time()
        while available() < minimum:
            time.sleep(15)
        started = time.time()
        for attempt in range(1, 7):
            run = subprocess.run(["repo", "--language=en", "test-file", "--json", path], capture_output=True, text=True)
            if run.returncode != 75:
                break
            time.sleep(20)
        log = os.path.join(folder, f"{int(started)}-{index}.log")
        with open(log, "w", encoding="utf-8") as handle:
            handle.write(run.stdout + "\n--- stderr\n" + run.stderr)
        try:
            document = json.loads(run.stdout)
            detail = {key: document["files"][0].get(key) for key in ("status", "pass", "fail", "error")} if document.get("files") else {"status": document.get("status")}
        except (ValueError, KeyError, IndexError):
            detail = {"status": "unparsed"}
        row = {"file": path, "exit": run.returncode, "attempts": attempt, "waited": round(started - waited), "seconds": round(time.time() - started), "log": os.path.basename(log), **detail}
    with open(results, "a", encoding="utf-8") as handle:
        handle.write(json.dumps(row, ensure_ascii=False) + "\n")

"""🚨️ The compiler errors of the newest native-driver run, without its warnings: driver-errors.py [lines per error]"""
import glob, json, os, re, sys
root = os.path.realpath("/Users/ueli/.l/1bb3/x/p-fb6e48d8/m/components/runs")
run = max(glob.glob(root + "/*"), key=os.path.getmtime)
depth = int(sys.argv[1]) if len(sys.argv) > 1 else 14
for path in sorted(glob.glob(run + "/l/cargo-*")):
    seen = set()
    for line in open(path, errors="replace"):
        text = None
        if line.startswith("{"):
            try: row = json.loads(line)
            except ValueError: continue
            message = row.get("message") if row.get("reason") == "compiler-message" else None
            if message and message["level"].startswith("error"): text = message.get("rendered") or message["message"]
        elif re.match(r"\s*error(\[E\d+\])?:", re.sub(r"\x1b\[[0-9;]*m", "", line)): text = line
        if text:
            text = "\n".join(part[:260] for part in re.sub(r"\x1b\[[0-9;]*m", "", text).splitlines()[:depth])
            if text not in seen: seen.add(text); print(os.path.basename(path), text, "--", sep="\n")

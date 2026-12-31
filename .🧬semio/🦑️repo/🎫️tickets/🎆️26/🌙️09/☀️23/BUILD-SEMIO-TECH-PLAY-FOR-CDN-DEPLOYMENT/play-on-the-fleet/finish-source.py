"""🧷️ Brings a laid source folder to the state it is sent in, after whole-source.py ended well: every file that live changed since is taken anew, stdio's generated files are written fresh into the folder, link-time optimisation goes off in the workspace manifests. Reads live, writes only the folder. Says what changed; a file that live no longer has is named and stays. Usage: python3 -I finish-source.py <laid folder> <log of whole-source.py>"""
import os, shutil, subprocess, sys

LIVE = "/Users/ueli/Documents/semio/"
HERE = os.path.dirname(os.path.abspath(__file__))
folder, log = os.path.abspath(sys.argv[1]), open(sys.argv[2], encoding="utf8").read()
if not log.rstrip().endswith("EXIT 0") or " laid, " not in log:
    raise SystemExit("the laying has not ended well")
if (os.path.realpath(folder) + "/").startswith(LIVE):
    raise SystemExit("this is the checkout")
own = {"🌎️hub/🧩️compositions/🗄️stdio/🤖️generated"}
taken, gone, count = [], [], 0
for base, _, names in os.walk(folder):
    for name in names:
        path = os.path.join(base, name)
        short = os.path.relpath(path, folder)
        count += 1
        try:
            live = os.stat(LIVE + short)
        except FileNotFoundError:
            if not any(short.startswith(place + "/") for place in own):
                gone.append(short)
            continue
        laid = os.stat(path)
        if (live.st_size, live.st_mtime_ns) != (laid.st_size, laid.st_mtime_ns) and open(LIVE + short, "rb").read() != open(path, "rb").read():
            shutil.copy2(LIVE + short, path + ".new")
            os.replace(path + ".new", path)
            taken.append(short)
print(count, "files; taken anew from live:", len(taken), *taken[:12], sep="\n  ")
print("no longer on live:", len(gone), *gone[:12], sep="\n  ")
for command in (["bun", HERE + "/stdio-generated-fresh.ts", folder], [sys.executable, "-I", HERE + "/lto-off-in-source.py", folder]):
    done = subprocess.run(command, capture_output=True, text=True, cwd=LIVE)
    print(done.stdout.strip()[-600:], done.stderr.strip()[-600:])
    if done.returncode:
        raise SystemExit(f"NOT ready: {os.path.basename(command[-2])} ended with {done.returncode}")
print("ready")

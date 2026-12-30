"""🧪️ Runs latch-never-strands.py on scratch copies of the three trees: `latch-dry.py <scratch>`."""
import os, shutil, subprocess, sys

exec(open("latch-never-strands.py", encoding="utf-8").read().split("ARMING = ")[0])
files = [LATCH, RECORD, RETIREMENT, LAWS, D3 + "⏯️tool-run/🦀️.rs", D2 + "⏯️tool-run/🦀️.rs", D3 + "🪟️window-addressing/🦀️.rs", D2 + "🦀️.rs"]
for name, root in (("r", os.path.expanduser("~/.l/3f08/release27")), ("i", os.path.expanduser("~/.l/3f08/import27")), ("l", "/Users/ueli/Documents/semio")):
    for file in files:
        target = f"{sys.argv[1]}/{name}/{file}"
        os.makedirs(os.path.dirname(target), exist_ok=True)
        shutil.copy(f"{root}/{file}", target)
    result = subprocess.run(["python3", "-I", "latch-never-strands.py", f"{sys.argv[1]}/{name}"], capture_output=True, text=True)
    print(name, result.returncode, result.stderr[-500:])
    for file in files[4:]:
        before, after = open(f"{root}/{file}").read(), open(f"{sys.argv[1]}/{name}/{file}").read()
        print("  moved-calls", after.count("note_window_inputs_moved"), file.split("/")[3][:6], file.split("/")[-2])

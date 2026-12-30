"""🚦️ Runs one tool command while holding one of the machine-wide slots of its lane, first come first served, so that parallel modellers never exhaust the memory: `python3 slot.py <command...>`. Lanes: `proof` (full proofs), `render` (sheets and previews), `quick` (validators and checks)."""
import fcntl, os, pathlib, subprocess, sys, time

asked = time.time()
command = " ".join(sys.argv[1:])
lane, slots = ("proof", 2) if "--volumes" in command else ("render", 6) if any(name in command for name in ("sheet", "r3-2d", "preview", "look", "shot")) else ("quick", 4)
FOLDER = pathlib.Path(__file__).parent / "🗑️generated" / "slots" / lane
FOLDER.mkdir(parents=True, exist_ok=True)
queue = open(FOLDER / "queue", "a")
fcntl.flock(queue, fcntl.LOCK_EX)
handles = [open(FOLDER / str(index), "a") for index in range(slots)]
while True:
    for handle in handles:
        try:
            fcntl.flock(handle, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except OSError:
            continue
        queue.close()
        started = time.time()
        code = subprocess.run(sys.argv[1:], stdin=subprocess.DEVNULL).returncode
        with open(FOLDER / "ledger", "a") as ledger:
            ledger.write(f"{started:.0f} {time.time() - started:.1f} {started - asked:.1f} {code}\n")
        sys.exit(code)
    time.sleep(0.1)

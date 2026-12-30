"""🚦️ Runs a test in the first free of three places, in the order of arrival. The first is always open, the others only with enough free memory."""
import fcntl, os, re, signal, subprocess, sys, time

NEEDED_MB = (0, 4200, 6000)
HERE = os.path.dirname(os.path.abspath(__file__))

def available_mb():
    text = subprocess.run(["vm_stat"], capture_output=True, text=True).stdout
    page = int(re.search(r"page size of (\d+)", text)[1])
    kinds = ("free", "inactive", "speculative")
    return sum(int(re.search(rf"Pages {kind}:\s+(\d+)", text)[1]) for kind in kinds) * page // 1048576

def first(queue, own):
    for name in sorted(os.listdir(queue)):
        if name == own:
            return True
        try:
            os.kill(int(name.split("-")[1]), 0)
            return False
        except ProcessLookupError:
            try:
                os.remove(os.path.join(queue, name))
            except FileNotFoundError:
                pass
    return True

def place():
    folder = os.path.join(HERE, "🗑️generated")
    queue = os.path.join(folder, "test-queue")
    os.makedirs(queue, exist_ok=True)
    own = f"{time.time_ns():020d}-{os.getpid()}"
    entry = os.path.join(queue, own)
    open(entry, "w").close()
    try:
        return wait(folder, queue, own)
    finally:
        os.remove(entry)

def wait(folder, queue, own):
    files = [open(os.path.join(folder, name), "a") for name in ("test.lock", "test-2.lock", "test-3.lock")]
    while True:
        if not first(queue, own):
            time.sleep(0.5)
            continue
        free = available_mb()
        for file, needed in zip(files, NEEDED_MB):
            if free < needed:
                continue
            try:
                fcntl.flock(file, fcntl.LOCK_EX | fcntl.LOCK_NB)
                return file
            except BlockingIOError:
                pass
        time.sleep(1)

def main(command):
    if not command:
        return 2
    held = place()
    child = subprocess.Popen(command)
    for number in (signal.SIGINT, signal.SIGTERM, signal.SIGHUP):
        signal.signal(number, lambda received, _: child.send_signal(received))
    code = child.wait()
    held.close()
    return 128 - code if code < 0 else code

sys.exit(main(sys.argv[1:]))

#!/usr/bin/env python3
"""🎰️ Lays pool-0 and then pool-1 of the hub anew with live's own code, one after the other, and lets everybody else go first: whenever another copy waits for the machine's lock, this one stops at its next rest, hands the lock over and goes on when it is first again. Built from real-pool-copy.py. The kernel refuses every write outside the pool folder and the program's own work folder. Starts only with 28.5 GiB free and a fresh beat of the sync; stops below 26 GiB, at a beat older than 10 s and on SIGINT.
Usage: lay-pool-copies.py [--base <folder>] [--checkout <folder>] [--only-first]"""
import importlib.util, json, os, secrets, shutil, signal, subprocess, sys, time
HERE = os.path.dirname(os.path.abspath(__file__))
def module(name, path):
    spec = importlib.util.spec_from_file_location(name, path); held = importlib.util.module_from_spec(spec); spec.loader.exec_module(held); return held
real = module("real_pool_copy", HERE + "/real-pool-copy.py"); gentle = module("gentle_copy", real.SIBLING + "/gentle-copy.py"); say = real.say
def main(argv):
    base, checkout, only = os.path.expanduser("~/.l/3f08"), real.LIVE, ""
    while argv:
        if argv[0] == "--base": base, argv = argv[1], argv[2:]
        elif argv[0] == "--checkout": checkout, argv = argv[1], argv[2:]
        elif argv[0] == "--only-first": only, argv = "0", argv[1:]
        else: print(__doc__); return 2
    base, checkout = os.path.realpath(base), os.path.realpath(checkout); age = real.beat_age(); room = real.free(base) / 2 ** 30
    if age is None or age > 2 or room < 28.5: say(f"refused: beat {age}, {room:.1f} GiB free"); return 2
    work = os.path.join(real.LAYS, "lp-" + secrets.token_hex(2)); os.makedirs(work + "/stage/tree"); os.makedirs(work + "/tmp")
    with open(work + "/stage/stage.json", "w") as file: json.dump({"version": 1, "id": "lay-pool-copies", "lane": "agent", "title": "Empty / Leer", "after": [], "bases": {}, "deletes": []}, file)
    line = gentle.Line(gentle.SLOTS + "/copy.lock", gentle.ORDER, []); say("waiting for the lock"); line.take(); given = 0; why = None; asked = 0
    profile = f'(version 1)(allow default)(deny file-write* (subpath "/"))(allow file-write* (subpath "{base}") (subpath "{work}") (subpath "/dev"))'
    env = dict(os.environ, TMPDIR=work + "/tmp", BUN_RUNTIME_TRANSPILER_CACHE_PATH="0", SEMIO_REPO_CHANGES="off", SEMIO_LAND_REMOTE="never", SEMIO_REPO_SELF_REINSTALL="off", GIT_CONFIG_COUNT="1", GIT_CONFIG_KEY_0="core.fsmonitor", GIT_CONFIG_VALUE_0="false", GIT_OPTIONAL_LOCKS="0")
    child = subprocess.Popen(["/usr/bin/nice", "-n", "19", "/usr/bin/sandbox-exec", "-p", profile, shutil.which("bun"), HERE + "/lay-pool-copies.ts", checkout, base, work, only or "both"], cwd=checkout, env=env, start_new_session=True)
    def stop(*_):
        nonlocal why; why = why or "interrupted"
    signal.signal(signal.SIGINT, stop); signal.signal(signal.SIGTERM, stop)
    while child.poll() is None:
        age = real.beat_age(); room = real.free(base) / 2 ** 30
        if age is None or age > 10: why = why or f"the sync's last beat is {age} s old"
        if room < 26: why = why or f"only {room:.1f} GiB free"
        if why and not asked: say("stopping: " + why); os.killpg(child.pid, signal.SIGINT); asked = time.monotonic()
        if not why and line.held and line.others():
            open(work + "/pause", "w").close(); end = time.monotonic() + 30
            while not os.path.exists(work + "/paused") and time.monotonic() < end and child.poll() is None: time.sleep(.1)
            if os.path.exists(work + "/paused"):
                given += 1; line.since = time.time_ns(); open(line.name(), "w").close(); line.held = False; gentle.fcntl.flock(line.lock, gentle.fcntl.LOCK_UN); line.take()
            os.unlink(work + "/pause")
        time.sleep(1)
    say(f"ended with {child.returncode}, gave way {given} times, {real.free(base) / 2 ** 30:.2f} GiB free" + (f", stopped: {why}" if why else "")); shutil.rmtree(work); return child.returncode
if __name__ == "__main__": sys.exit(main(sys.argv[1:]))

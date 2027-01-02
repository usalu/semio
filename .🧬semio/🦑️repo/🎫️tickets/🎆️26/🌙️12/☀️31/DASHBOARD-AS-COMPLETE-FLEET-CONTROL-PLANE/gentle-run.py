#!/usr/bin/env python3
"""🪶️ gentle-run.py <minutes to wait> <command>... | --test: runs one command on the hub only while it is calm (the small Macs wait less than 250 ms for the store, nothing heavy of ours runs, 28 GiB are free) and ends it at once when somebody asks for the turn, the hub gets tight or the disk falls below 25 GiB. By word of the coordinating session, 1 January 2027. Exit 75: not begun; 76: ended for somebody else; else the exit of the command.
@see ../../☀️27/FAST-LANDINGS-AND-TESTS/hub-calm.py"""
import fcntl, importlib.util, os, pathlib, shutil, signal, subprocess, sys, time

LIMIT, BEGIN_GIB, STOP_GIB = 250, 28, 25
LOOKED = [0.0]


def hub():
    path = next(pathlib.Path(__file__).resolve().parents[2].glob("*27/FAST-LANDINGS-AND-TESTS/hub-calm.py"))
    spec = importlib.util.spec_from_file_location("hub_calm", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def free():
    return shutil.disk_usage("/System/Volumes/Data").free / 2**30


def may_begin(calm):
    wait = calm.store()[0]
    return wait is not None and wait < LIMIT and calm.calm() and free() >= BEGIN_GIB


def must_end(calm):
    if os.path.exists(calm.S + "light-turns/another-heavy-turn") or calm.rests() or free() < STOP_GIB:
        return True
    due = time.time() - LOOKED[0] >= 60
    if due:
        LOOKED[0] = time.time()
    return due and calm.over()


def watch(command, end, pause):
    child = subprocess.Popen(command, start_new_session=True)
    while True:
        try:
            return child.wait(pause)
        except subprocess.TimeoutExpired:
            if end():
                os.killpg(child.pid, signal.SIGTERM)
                try:
                    child.wait(10)
                except subprocess.TimeoutExpired:
                    os.killpg(child.pid, signal.SIGKILL)
                    child.wait()
                return 76


def test():
    began = time.time()
    assert watch(["sh", "-c", "sleep 60 & wait"], lambda: True, 0.2) == 76 and time.time() - began < 5
    assert watch(["sh", "-c", "exit 3"], lambda: False, 0.2) == 3
    class Calm:
        S = "/nowhere/"
        store = staticmethod(lambda: (Calm.wait, {}))
        calm = staticmethod(lambda: True)
    for wait, want in ((249, True), (250, False), (None, False)):
        Calm.wait = wait
        assert may_begin(Calm) == (want and free() >= BEGIN_GIB)
    print("passes")


def main(arguments):
    if arguments == ["--test"]:
        return test()
    calm, last = hub(), time.time() + 60 * float(arguments[0])
    while True:
        if may_begin(calm):
            with open(calm.PLACE, "a") as place:
                try:
                    fcntl.flock(place, fcntl.LOCK_EX | fcntl.LOCK_NB)
                    print(time.strftime("%T"), "begins", flush=True)
                    return watch(arguments[1:], lambda: must_end(calm), 10)
                except BlockingIOError:
                    pass
        if time.time() > last:
            print("not begun: the hub did not get calm", flush=True)
            return 75
        time.sleep(30)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

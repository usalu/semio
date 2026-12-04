import json, os, sys

fixture = json.load(open(sys.argv[1], encoding="utf8"))
live, me = int(sys.argv[2]), int(sys.argv[3])


def windows_alive(pid):
    from ctypes import WinDLL, get_last_error, wintypes

    kernel = WinDLL("kernel32", use_last_error=True)
    open_process = kernel.OpenProcess
    open_process.argtypes = (wintypes.DWORD, wintypes.BOOL, wintypes.DWORD)
    open_process.restype = wintypes.HANDLE
    wait = kernel.WaitForSingleObject
    wait.argtypes = (wintypes.HANDLE, wintypes.DWORD)
    wait.restype = wintypes.DWORD
    close = kernel.CloseHandle
    close.argtypes = (wintypes.HANDLE,)
    close.restype = wintypes.BOOL
    handle = open_process(0x00100000, False, pid)
    if not handle:
        return get_last_error() == 5
    try:
        return wait(handle, 0) == 0x00000102
    finally:
        close(handle)


def alive(pid):
    if os.name == "nt":
        return windows_alive(pid)
    try:
        os.kill(pid, 0)
        return True
    except PermissionError:
        return True
    except OSError:
        return False


def decide(owner, reentrant):
    pid = {"none": None, "dead": 999999, "corrupt": None, "live": live, "self": me}[owner]
    if pid is None or not alive(pid):
        return "taken"
    return "taken" if pid == me and reentrant else "busy"


def release_generations(rows):
    results = {}
    for row in rows:
        held = set()
        states = []
        for step in row["steps"]:
            if "take" in step:
                held.add(step["take"])
            else:
                held.discard(step["release"])
            states.append(bool(held))
        results[row["name"]] = states
    return results


if len(sys.argv) > 4 and sys.argv[4] == "generations":
    print(json.dumps(release_generations(fixture["generations"])))
    sys.exit(0)


print(json.dumps({row["name"]: decide(row["owner"], row["reentrant"]) for row in fixture["scenarios"]}, ensure_ascii=False, sort_keys=True))

"""🍎️ Attach a macOS boot identity and sleep assertion to the release runner."""
from contextlib import contextmanager
import ctypes
import json
from pathlib import Path
import runpy
import subprocess
import sys

ASSERTION_TYPE = b"PreventUserIdleSystemSleep"
ASSERTION_TITLE = b"Semio Play release supervisor"
CF_UTF8 = 0x08000100
ASSERTION_LEVEL_ON = 255


@contextmanager
def hold_idle_sleep():
    core = ctypes.CDLL("/System/Library/Frameworks/CoreFoundation.framework/CoreFoundation")
    power = ctypes.CDLL("/System/Library/Frameworks/IOKit.framework/IOKit")
    core.CFStringCreateWithCString.argtypes = [ctypes.c_void_p, ctypes.c_char_p, ctypes.c_uint32]
    core.CFStringCreateWithCString.restype = ctypes.c_void_p
    core.CFRelease.argtypes = [ctypes.c_void_p]
    core.CFRelease.restype = None
    power.IOPMAssertionCreateWithName.argtypes = [ctypes.c_void_p, ctypes.c_uint32, ctypes.c_void_p, ctypes.POINTER(ctypes.c_uint32)]
    power.IOPMAssertionCreateWithName.restype = ctypes.c_int32
    power.IOPMAssertionRelease.argtypes = [ctypes.c_uint32]
    power.IOPMAssertionRelease.restype = ctypes.c_int32
    kind = core.CFStringCreateWithCString(None, ASSERTION_TYPE, CF_UTF8)
    title = core.CFStringCreateWithCString(None, ASSERTION_TITLE, CF_UTF8)
    handle = ctypes.c_uint32()
    try:
        if not kind or not title:
            raise RuntimeError("Cannot allocate the macOS power assertion name")
        code = power.IOPMAssertionCreateWithName(kind, ASSERTION_LEVEL_ON, title, ctypes.byref(handle))
        if code:
            raise RuntimeError(f"macOS refused the idle-sleep assertion ({code:#x})")
    finally:
        if kind:
            core.CFRelease(kind)
        if title:
            core.CFRelease(title)
    try:
        yield
    finally:
        code = power.IOPMAssertionRelease(handle)
        if code:
            print(f"macOS could not release the idle-sleep assertion ({code:#x})", file=sys.stderr)


def main():
    runner, state, repo, *mode = sys.argv[1:]
    if mode not in ([], ["--launchd-command"]):
        raise ValueError("Invalid Darwin release command mode")
    boot = subprocess.check_output(["/usr/sbin/sysctl", "-n", "kern.bootsessionuuid"], text=True).strip()
    recipe = runpy.run_path(str(Path(__file__).with_name("release_recipe.py")))
    command = recipe["release_argv"](repo)
    sys.argv = [runner, "run", "--state", state, "--boot-id", boot, "--", *command]
    with hold_idle_sleep():
        if not mode:
            runpy.run_path(runner, run_name="__main__")
        backend = runpy.run_path(str(Path(__file__).with_name("launchd-release-command.py")))
        run = runpy.run_path(runner)["run"]
        receipt = run(state, boot, command, spawn=backend["spawn_release_command"])
        print(json.dumps(receipt, ensure_ascii=False, sort_keys=True), flush=True)
        return 0 if receipt.get("state") == "succeeded" and receipt.get("exitCode") == 0 else 1


if __name__ == "__main__":
    sys.exit(main())

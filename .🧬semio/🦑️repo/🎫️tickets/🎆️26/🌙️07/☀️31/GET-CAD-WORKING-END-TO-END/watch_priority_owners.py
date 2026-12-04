"""⏳️ Explicit bounded watcher owners and conservative cross-platform liveness."""
import argparse
import hashlib
import json
import os
import re


def positive_pid(value):
    """🔢️ Refuse zero, signs, overflow and non-decimal process identities."""
    if not re.fullmatch(r"[0-9]+",value) or not 1<=int(value)<=2147483647:
        raise argparse.ArgumentTypeError("wait PID must be a positive bounded integer")
    return int(value)


def parse_watch_args(argv=None):
    """🧷️ Names a unique evidence label and one or more distinct priority owners."""
    parser=argparse.ArgumentParser()
    parser.add_argument("--wait-pid",action="append",type=positive_pid,required=True)
    parser.add_argument("--label",required=True)
    args=parser.parse_args(argv)
    if not re.fullmatch(r"[a-z0-9]+(?:-[a-z0-9]+)*",args.label) or len(args.label)>32:
        parser.error("label must contain at most 32 lowercase letters, digits or single hyphens")
    if len(args.wait_pid)!=len(set(args.wait_pid)):
        parser.error("wait PIDs must be distinct")
    return args


def windows_process_state(pid,kernel,last_error):
    """🪟️ Distinguish an absent process from an inaccessible Windows process."""
    import ctypes
    from ctypes import wintypes
    kernel.OpenProcess.argtypes=[wintypes.DWORD,wintypes.BOOL,wintypes.DWORD]
    kernel.OpenProcess.restype=wintypes.HANDLE
    kernel.GetExitCodeProcess.argtypes=[wintypes.HANDLE,ctypes.POINTER(wintypes.DWORD)]
    kernel.GetExitCodeProcess.restype=wintypes.BOOL
    kernel.CloseHandle.argtypes=[wintypes.HANDLE]
    kernel.CloseHandle.restype=wintypes.BOOL
    handle=kernel.OpenProcess(0x1000,False,pid)
    if not handle:return "absent" if last_error()==87 else "unknown"
    try:
        code=wintypes.DWORD()
        if not kernel.GetExitCodeProcess(handle,ctypes.byref(code)):return "unknown"
        return "live" if code.value==259 else "absent"
    finally:kernel.CloseHandle(handle)


def process_state(pid):
    """🔎️ Return live, absent or unknown without signalling the process."""
    if not isinstance(pid,int) or isinstance(pid,bool) or not 1<=pid<=2147483647:return "unknown"
    if os.name=="nt":
        import ctypes
        try:return windows_process_state(pid,ctypes.WinDLL("kernel32",use_last_error=True),ctypes.get_last_error)
        except (OSError,ValueError,OverflowError,AttributeError):return "unknown"
    try:os.kill(pid,0);return "live"
    except ProcessLookupError:return "absent"
    except (OSError,OverflowError):return "unknown"


def alive(pid):
    """⏳️ Hold the wait until process absence is established."""
    return process_state(pid)!="absent"


def confirmed_alive(pid):
    """🛂️ Require positive evidence for an enforcing owner."""
    return process_state(pid)=="live"


def owners(args):
    """🧾️ Makes all explicitly supplied owners visible in watcher evidence."""
    return {f"pid-{pid}":pid for pid in args.wait_pid}

def claim_expired_histories(paths, histories, pending, output, prefix):
    """🔒️ Claim each pending platform once, whether selected alone or in a batch."""
    if any(path.read_text(encoding="utf-8") != histories[worker] for worker, path in paths.items()):
        raise ValueError("Platform history changed before expiry renewal")
    held = []
    try:
        for worker in sorted(pending):
            digest = hashlib.sha256(json.dumps({worker: histories[worker]}, sort_keys=True).encode()).hexdigest()
            claim_path = output / f"{prefix}-{digest[:32]}.owner"
            with claim_path.open("x", encoding="utf-8") as claim:
                held.append(claim_path)
                json.dump({"pid":os.getpid(),"worker":worker,"historySha256":digest},claim)
                claim.flush()
                os.fsync(claim.fileno())
        if any(path.read_text(encoding="utf-8") != histories[worker] for worker, path in paths.items()):
            raise ValueError("Platform history changed after expiry renewal")
    except (OSError,ValueError):
        for path in held:
            path.unlink()
        raise

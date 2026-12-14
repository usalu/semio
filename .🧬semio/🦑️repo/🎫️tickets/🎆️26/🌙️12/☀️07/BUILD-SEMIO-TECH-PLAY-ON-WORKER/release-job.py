#!/usr/bin/env python3
"""🔒️ Run one repository release with a durable, boot-fenced outcome."""
import argparse
import contextlib
import errno
import json
import os
from pathlib import Path
import subprocess
import sys
import time
import uuid

if os.name == "nt":
    import msvcrt
else:
    import fcntl


@contextlib.contextmanager
def held_lock(path):
    with open(path, "a+b") as lock:
        if os.name == "nt":
            lock.seek(0, os.SEEK_END)
            if lock.tell() == 0:
                lock.write(b"0")
                lock.flush()
            lock.seek(0)
            try:
                msvcrt.locking(lock.fileno(), msvcrt.LK_NBLCK, 1)
            except OSError as error:
                raise RuntimeError("release job already owned") from error
        else:
            try:
                fcntl.flock(lock.fileno(), fcntl.LOCK_EX | fcntl.LOCK_NB)
            except BlockingIOError as error:
                raise RuntimeError("release job already owned") from error
        try:
            yield
        finally:
            if os.name == "nt":
                lock.seek(0)
                msvcrt.locking(lock.fileno(), msvcrt.LK_UNLCK, 1)
            else:
                fcntl.flock(lock.fileno(), fcntl.LOCK_UN)


def atomic_receipt(path, receipt):
    temporary = path.with_name(path.name + "." + uuid.uuid4().hex + ".tmp")
    try:
        with open(temporary, "x", encoding="utf-8", newline="\n") as stream:
            json.dump(receipt, stream, ensure_ascii=False, sort_keys=True)
            stream.write("\n")
            stream.flush()
            os.fsync(stream.fileno())
        os.replace(temporary, path)
        if os.name != "nt":
            descriptor = os.open(path.parent, os.O_RDONLY)
            try:
                os.fsync(descriptor)
            finally:
                os.close(descriptor)
    finally:
        temporary.unlink(missing_ok=True)


def sync_directory(path):
    if os.name != "nt":
        descriptor = os.open(path, os.O_RDONLY)
        try:
            os.fsync(descriptor)
        finally:
            os.close(descriptor)


def pid_is_dead(pid):
    if type(pid) is not int or pid <= 0 or pid > 2147483647:
        return False
    if os.name == "nt":
        import ctypes
        from ctypes import wintypes
        kernel = ctypes.WinDLL("kernel32", use_last_error=True)
        kernel.OpenProcess.argtypes = [wintypes.DWORD, wintypes.BOOL, wintypes.DWORD]
        kernel.OpenProcess.restype = wintypes.HANDLE
        kernel.WaitForSingleObject.argtypes = [wintypes.HANDLE, wintypes.DWORD]
        kernel.WaitForSingleObject.restype = wintypes.DWORD
        kernel.CloseHandle.argtypes = [wintypes.HANDLE]
        kernel.CloseHandle.restype = wintypes.BOOL
        handle = kernel.OpenProcess(0x00100000, False, pid)
        if not handle:
            return ctypes.get_last_error() == 87
        try:
            return kernel.WaitForSingleObject(handle, 0) == 0
        finally:
            kernel.CloseHandle(handle)
    try:
        os.kill(pid, 0)
        return False
    except OSError as error:
        return error.errno == errno.ESRCH


def archive_path(state, attempt):
    if not isinstance(attempt, str) or len(attempt) != 32 or any(char not in "0123456789abcdef" for char in attempt):
        raise ValueError("exact release attempt identity required")
    return state / ("attempt-" + attempt + ".json")


def preserve_receipt(active, destination, data):
    try:
        os.link(active, destination)
    except FileExistsError:
        if destination.read_bytes() != data:
            raise RuntimeError("release archive identity differs")


def arm_retry(state, attempt, boot_id=None):
    state = Path(state).resolve()
    archive = archive_path(state, attempt)
    if not state.is_dir():
        raise RuntimeError("release state is absent")
    with held_lock(state / "job.lock"):
        active, armed = state / "receipt.json", state / "armed.json"
        data = active.read_bytes()
        receipt = json.loads(data)
        if receipt.get("version") != 1 or receipt.get("attempt") != attempt or not isinstance(receipt.get("argv"), list) or not isinstance(receipt.get("cwd"), str):
            raise RuntimeError("exact release attempt required")
        if receipt.get("state") == "running":
            if not isinstance(boot_id, str) or not boot_id or receipt.get("bootId") != boot_id:
                raise RuntimeError("exact interrupted boot identity required")
            if not pid_is_dead(receipt.get("ownerPid")) or not pid_is_dead(receipt.get("childPid")):
                raise RuntimeError("interrupted release processes are not verified dead")
        elif receipt.get("state") != "failed":
            raise RuntimeError("terminal failed or verified interrupted attempt required")
        preserve_receipt(active, archive, data)
        preserve_receipt(active, armed, data)
        sync_directory(state)
        if active.read_bytes() != data:
            raise RuntimeError("release identity changed during retry authorization")
        active.unlink()
        sync_directory(state)
        return archive


def run(state, boot_id, argv, cwd=None, spawn=None):
    if not boot_id or len(boot_id) > 1024 or any(ord(char) < 32 for char in boot_id):
        raise ValueError("a bounded boot identity is required")
    if len(argv) < 3 or Path(argv[0]).name.lower() not in ("repo", "repo.exe") or argv[1] != "run":
        raise ValueError("one explicit repo run command is required")
    cwd = str(Path(cwd or os.getcwd()).resolve())
    state = Path(state).resolve()
    state.mkdir(parents=True, exist_ok=True)
    with held_lock(state / "job.lock"):
        path = state / "receipt.json"
        prior_data = path.read_bytes() if path.exists() else None
        prior = json.loads(prior_data) if prior_data is not None else None
        armed = state / "armed.json"
        if prior is None and armed.exists():
            authority = json.loads(armed.read_text(encoding="utf-8"))
            if authority.get("version") != 1 or authority.get("state") not in ("failed", "running") or authority.get("argv") != argv or authority.get("cwd") != cwd:
                raise RuntimeError("armed release identity differs or is invalid")
        if prior is not None:
            if prior.get("version") != 1 or prior.get("argv") != argv or prior.get("cwd") != cwd:
                raise RuntimeError("existing release identity differs or is invalid")
            if prior.get("state") in ("succeeded", "failed"):
                return prior
            if prior.get("state") not in ("starting", "running") or not isinstance(prior.get("bootId"), str):
                raise RuntimeError("existing release receipt is invalid")
            if prior["bootId"] == boot_id:
                raise RuntimeError("unfinished release from this boot is not replayed")
            preserve_receipt(path, archive_path(state, prior.get("attempt")), prior_data)
            sync_directory(state)
        attempt = uuid.uuid4().hex
        receipt = {"version": 1, "argv": argv, "cwd": cwd, "bootId": boot_id, "attempt": attempt,
                   "state": "starting", "ownerPid": os.getpid(), "startedAtMs": time.time_ns() // 1_000_000,
                   "log": "attempt-" + attempt + ".log"}
        atomic_receipt(path, receipt)
        if armed.exists():
            armed.unlink()
            sync_directory(state)
        with open(state / receipt["log"], "xb", buffering=0) as log:
            try:
                child = (spawn or subprocess.Popen)(argv, cwd=cwd, stdin=subprocess.DEVNULL, stdout=log, stderr=subprocess.STDOUT, shell=False)
            except OSError as error:
                receipt.update(state="failed", exitCode=None, error=str(error), endedAtMs=time.time_ns() // 1_000_000)
                atomic_receipt(path, receipt)
                return receipt
            receipt.update(state="running", childPid=child.pid)
            atomic_receipt(path, receipt)
            code = child.wait()
            os.fsync(log.fileno())
        receipt.update(state="succeeded" if code == 0 else "failed", exitCode=code, endedAtMs=time.time_ns() // 1_000_000)
        atomic_receipt(path, receipt)
        return receipt


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="action", required=True)
    command = commands.add_parser("run")
    command.add_argument("--state", required=True)
    command.add_argument("--boot-id", required=True)
    command.add_argument("command", nargs=argparse.REMAINDER)
    retry = commands.add_parser("arm-retry")
    retry.add_argument("--state", required=True)
    retry.add_argument("--attempt", required=True)
    retry.add_argument("--boot-id")
    options = parser.parse_args()
    try:
        if options.action == "arm-retry":
            archive = arm_retry(options.state, options.attempt, options.boot_id)
            print(json.dumps({"armed": options.attempt, "archive": str(archive)}, ensure_ascii=False), flush=True)
            return 0
        argv = options.command[1:] if options.command[:1] == ["--"] else options.command
        receipt = run(options.state, options.boot_id, argv)
    except (OSError, ValueError, RuntimeError, json.JSONDecodeError) as error:
        print(str(error), file=sys.stderr)
        return 2
    print(json.dumps(receipt, ensure_ascii=False, sort_keys=True), flush=True)
    return 0 if receipt["state"] == "succeeded" and receipt.get("exitCode") == 0 else 1


if __name__ == "__main__":
    sys.exit(main())

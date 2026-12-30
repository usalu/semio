"""🔎 Observe a noncooperative scratch writer while the compiled native lock is held."""

import ctypes
import errno
import hashlib
import os
from pathlib import Path
import select
import subprocess
import sys
import tempfile

HERE = Path(__file__).parent
PROBE = HERE / '🗑️generated/native-owner-lock-probe'
EXPECTED = 'cac15bf22d8bca1f973c0fd26a96b391c96fd5e92b9fcb77cbb22c06e36c4eca'


def legacy(directory):
    """✍️ A synthetic prior writer that deliberately ignores the new lock."""
    print('ready', flush=True)
    for line in sys.stdin:
        if line.strip() == 'write':
            with (Path(directory) / 'journal').open('ab') as stream:
                stream.write(b'legacy-owned-work\n'); stream.flush(); os.fsync(stream.fileno())
            print('wrote', flush=True)
        elif line.strip() == 'stop': return


def line(process):
    """⏱️ Bound a child handshake."""
    if not select.select([process.stdout], [], [], 5)[0]: raise TimeoutError('scratch child')
    return process.stdout.readline().strip()


def observed_birth(pid):
    """🪪 Read the same macOS process birth fields as the native identity module."""
    class Process(ctypes.Structure):
        _fields_ = [('ids', ctypes.c_uint32 * 12), ('names', ctypes.c_ubyte * 48), ('groups', ctypes.c_uint32 * 6), ('seconds', ctypes.c_uint64), ('microseconds', ctypes.c_uint64)]
    record = Process()
    api = ctypes.CDLL(None, use_errno=True).proc_pidinfo
    api.argtypes = [ctypes.c_int, ctypes.c_int, ctypes.c_uint64, ctypes.c_void_p, ctypes.c_int]
    api.restype = ctypes.c_int
    count = api(pid, 3, 0, ctypes.byref(record), ctypes.sizeof(record))
    if count != ctypes.sizeof(record) or record.ids[3] != pid or record.ids[1] == 5 or not record.seconds:
        return None
    return record.seconds * 1000 + record.microseconds // 1000


def absent(pid):
    """🕳️ Only ESRCH is an affirmative absence; all other errors remain unknown."""
    try: os.kill(pid, 0)
    except OSError as error: return error.errno == errno.ESRCH
    return False


def boot_epoch():
    """🥾 Read the same macOS boot anchor as the native identity module."""
    class Timeval(ctypes.Structure):
        _fields_ = [('seconds', ctypes.c_int64), ('micros', ctypes.c_int32)]
    value = Timeval()
    size = ctypes.c_size_t(ctypes.sizeof(value))
    api = ctypes.CDLL(None, use_errno=True).sysctlbyname
    api.argtypes = [ctypes.c_char_p, ctypes.c_void_p, ctypes.POINTER(ctypes.c_size_t), ctypes.c_void_p, ctypes.c_size_t]
    api.restype = ctypes.c_int
    if api(b'kern.boottime', ctypes.byref(value), ctypes.byref(size), None, 0) != 0 or size.value != ctypes.sizeof(value) or value.seconds <= 0 or not 0 <= value.micros < 1_000_000: return None
    return value.seconds * 1000 + value.micros // 1000


def disposition(pid, expected_birth, sampled_birth, expected_boot, sampled_boot):
    """🚧 Refuse ownership when an old writer is live or cannot be identified."""
    if expected_boot is None or sampled_boot != expected_boot: return 'unknown'
    if absent(pid): return 'absent-pid-only'
    if sampled_birth is None or sampled_birth != expected_birth: return 'unknown'
    return 'live'


def run():
    """🧪 Exercise actual native lock and kernel birth observations on owned children."""
    if sys.platform != 'darwin': raise RuntimeError('macOS kernel probe only')
    if hashlib.sha256(PROBE.read_bytes()).hexdigest() != EXPECTED: raise ValueError('native probe identity changed')
    with tempfile.TemporaryDirectory(prefix='legacy-drain-', dir=HERE / '🗑️generated') as scratch:
        root = Path(scratch)
        child = subprocess.Popen([sys.executable, '-B', __file__, 'legacy', scratch], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
        owner = None
        try:
            assert line(child) == 'ready'
            birth = observed_birth(child.pid)
            boot = boot_epoch()
            if birth is None or boot is None or birth < boot: raise RuntimeError('kernel identity unavailable: fail closed')
            owner = subprocess.Popen([str(PROBE), 'hold', str(root / 'owner.lock')], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
            assert line(owner) == 'locked'
            assert disposition(child.pid, birth, observed_birth(child.pid), boot, boot_epoch()) == 'live'
            assert disposition(child.pid, birth, None, boot, boot_epoch()) == 'unknown'
            assert disposition(child.pid, birth + 1, observed_birth(child.pid), boot, boot_epoch()) == 'unknown'
            assert disposition(child.pid, birth, observed_birth(child.pid), boot + 1, boot_epoch()) == 'unknown'
            child.stdin.write('write\n'); child.stdin.flush()
            assert line(child) == 'wrote'
            assert (root / 'journal').read_bytes() == b'legacy-owned-work\n'
            child.stdin.write('stop\n'); child.stdin.flush()
            assert child.wait(timeout=5) == 0
            assert disposition(child.pid, birth, observed_birth(child.pid), boot, boot_epoch()) == 'absent-pid-only'
            owner.stdin.write('release\n'); owner.stdin.flush()
            assert owner.wait(timeout=5) == 0
        finally:
            for process in (child, owner):
                if process is not None and process.poll() is None:
                    process.kill(); process.wait(timeout=5)
    print('native lock coexisted with live noncooperative writer; matching birth blocked, unknown identity blocked, exited PID absent')


if __name__ == '__main__':
    if len(sys.argv) > 1: legacy(sys.argv[2])
    else: run()

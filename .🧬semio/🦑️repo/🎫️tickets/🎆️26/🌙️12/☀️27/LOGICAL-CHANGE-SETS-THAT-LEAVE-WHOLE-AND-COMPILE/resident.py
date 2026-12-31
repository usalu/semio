"""🐘️ Resident memory of one process in MB through the system library: `ps` may not start inside the trial's sandbox."""
import ctypes
library=ctypes.CDLL(None)
def resident(pid):
    """📏️ `proc_pid_rusage`, version 0: 16 bytes of identity, then 64-bit counters, the seventh is the resident size. 0 when the process is gone."""
    record=(ctypes.c_uint64*64)()
    return record[8]//2**20 if library.proc_pid_rusage(pid,0,ctypes.byref(record))==0 else 0

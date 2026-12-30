"""✍️ Which processes wrote how much to the disk within <seconds>, with the free space before and after. Reads only the system's own counters; processes of other users (root) are not visible and are counted as not readable. usage: who-writes.py <seconds>"""
import ctypes, os, subprocess, sys, time
lib = ctypes.CDLL("/usr/lib/libproc.dylib", use_errno=True)
NAMES = "user system pkg_idle intr pageins wired resident footprint start exit cuser csystem cpkg cintr cpageins celapsed read written q0 q1 q2 q3 q4 q5 q6 billed serviced logical".split()
class Usage(ctypes.Structure): _fields_ = [("uuid", ctypes.c_uint8 * 16)] + [(n, ctypes.c_uint64) for n in NAMES] + [("rest", ctypes.c_uint64 * 40)]
def snapshot():
    rows = {}; hidden = 0
    for line in subprocess.run(["ps", "-axo", "pid=,user=,command="], capture_output=True, text=True, errors="replace").stdout.splitlines():
        pid, user, command = (line.split(None, 2) + ["", ""])[:3]; u = Usage()
        if lib.proc_pid_rusage(int(pid), 4, ctypes.byref(u)): hidden += 1; continue
        rows[int(pid)] = (u.start, u.written, u.logical, command)
    return rows, hidden
free = lambda: os.statvfs("/System/Volumes/Data").f_bavail * os.statvfs("/System/Volumes/Data").f_frsize / 2**30
a, _ = snapshot(); fa = free(); began = time.time(); seen = {}
while time.time() - began < int(sys.argv[1]):
    time.sleep(3); rows, hidden = snapshot(); seen.update(rows)
delta = {}
for pid, (start, written, logical, command) in seen.items():
    old = a.get(pid); base = old[1:3] if old and old[0] == start else (0, 0); delta[pid] = (written - base[0], logical - base[1], command)
print("free %.2f -> %.2f GiB in %.0f s | written by readable processes %.2f GiB | not readable %d processes" % (fa, free(), time.time() - began, sum(d[0] for d in delta.values()) / 2**30, hidden))
for pid, (written, logical, command) in sorted(delta.items(), key=lambda x: -x[1][0])[:16]:
    if written > 8 << 20: print("%6.0f MB written %6.0f MB logical pid %d ..%s" % (written / 2**20, logical / 2**20, pid, command[:60] + " … " + command[-90:] if len(command) > 150 else command))

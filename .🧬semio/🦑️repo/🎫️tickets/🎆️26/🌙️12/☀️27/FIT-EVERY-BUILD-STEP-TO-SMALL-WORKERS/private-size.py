"""⚖️ What deleting a folder would really free on APFS: the private bytes of its files (not shared with clones), beside the bytes `du` counts. Reads only. Usage: private-size.py <seconds each> <folder>..."""
import ctypes, os, struct, sys, time
libc = ctypes.CDLL(None, use_errno=True)
class A(ctypes.Structure): _fields_ = [("n", ctypes.c_ushort), ("r", ctypes.c_ushort), ("c", ctypes.c_uint), ("v", ctypes.c_uint), ("d", ctypes.c_uint), ("f", ctypes.c_uint), ("k", ctypes.c_uint)]
want = A(5, 0, 0, 0, 0, 0, 8)
def private(p):
    b = ctypes.create_string_buffer(32)
    return struct.unpack_from("<Iq", b)[1] if libc.getattrlist(os.fsencode(p), ctypes.byref(want), b, 32, 0x20 | 1) == 0 else 0
for top in sys.argv[2:]:
    n = held = own = 0; start = time.time(); whole = True
    for a, ds, fs in os.walk(top):
        for f in fs:
            p = os.path.join(a, f)
            try: s = os.lstat(p)
            except OSError: continue
            n += 1; held += s.st_blocks * 512; own += private(p) if s.st_blocks else 0
        if time.time() - start > float(sys.argv[1]): whole = False; break
    print(f"{os.path.basename(top)[:44]:44} {n:7} files  {held/2**30:7.2f} GiB held  {own/2**30:7.2f} GiB really its own {'' if whole else '(only a part looked at)'}", flush=True)

"""🧱️ What deleting folders would really free: the bytes no other clone shares (APFS private size), read only. private-bytes.py <seconds> <folder>...
@see man 2 getattrlist, ATTR_CMNEXT_PRIVATESIZE"""
import ctypes, os, struct, sys, time
libc = ctypes.CDLL(None, use_errno=True)
ask = struct.pack("HHIIIII", 5, 0, 0, 0, 0, 0, 8)
def private(path, buffer=ctypes.create_string_buffer(16)):
    if libc.getattrlist(os.fsencode(path), ask, buffer, 16, 0x21) != 0: return None
    return struct.unpack_from("=Iq", buffer)[1]
limit = float(sys.argv[1])
for root in sys.argv[2:]:
    start, files, own, allocated, failed, whole = time.time(), 0, 0, 0, 0, True
    device = os.lstat(root).st_dev
    for folder, names, entries in os.walk(root):
        names[:] = [n for n in names if os.lstat(os.path.join(folder, n)).st_dev == device]
        if time.time() - start > limit: whole = False; break
        for name in entries:
            path = os.path.join(folder, name)
            try: row = os.lstat(path)
            except OSError: continue
            files += 1; allocated += row.st_blocks * 512
            size = private(path)
            if size is None: failed += 1
            else: own += size
    print(root, files, "files, allocated MiB", allocated >> 20, "private MiB", own >> 20, "unreadable", failed, "whole" if whole else "CUT OFF", round(time.time() - start), "s")

"""📐️ Measures what a folder really holds alone on APFS (bytes not shared with a clone), read only: private-size.py <folder> [seconds]."""
import ctypes, os, struct, sys, time
libc = ctypes.CDLL(None, use_errno=True)
request = struct.pack("=HHIIIII", 5, 0, 0, 0, 0, 0, 0x8)
root, limit = sys.argv[1], time.time() + float(sys.argv[2] if len(sys.argv) > 2 else 50)
files = private = failed = 0
stack, whole, device = [root], True, os.lstat(root).st_dev
while stack:
    if time.time() > limit:
        whole = False
        break
    try:
        entries = list(os.scandir(stack.pop()))
    except OSError:
        failed += 1
        continue
    for entry in entries:
        if entry.is_dir(follow_symlinks=False):
            if entry.stat(follow_symlinks=False).st_dev == device: stack.append(entry.path)
        elif entry.is_file(follow_symlinks=False):
            answer = ctypes.create_string_buffer(12)
            if libc.getattrlist(os.fsencode(entry.path), request, answer, ctypes.c_size_t(12), ctypes.c_ulong(0x21)) != 0:
                failed += 1
                continue
            files += 1
            private += struct.unpack("=Iq", answer.raw)[1]
print(f"{os.path.basename(root)}: {files} files, {private / 2**30:.2f} GiB held alone, {failed} unread, {'complete' if whole else 'cut off by time'}")

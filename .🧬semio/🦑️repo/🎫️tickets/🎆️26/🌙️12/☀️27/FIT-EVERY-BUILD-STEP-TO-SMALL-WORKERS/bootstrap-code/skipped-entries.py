"""🕳️ Does deleting while listing skip entries? Builds an invented tree with the names of one store folder (empty files, below the given scratch folder) and removes it twice: listing and deleting in turns, as a recursive removal does, and listing whole first. Reads the store, writes only in the scratch folder. usage: skipped-entries.py <scratch folder> <real folder>"""
import ctypes, os, shutil, sys
libc = ctypes.CDLL(None, use_errno=True)
class Entry(ctypes.Structure): _fields_ = [("ino", ctypes.c_uint64), ("seek", ctypes.c_uint64), ("reclen", ctypes.c_uint16), ("namlen", ctypes.c_uint16), ("type", ctypes.c_uint8), ("name", ctypes.c_char * 1024)]
libc.fdopendir.restype = ctypes.c_void_p; libc.readdir.restype = ctypes.POINTER(Entry); libc.readdir.argtypes = libc.closedir.argtypes = [ctypes.c_void_p]
def listing(fd):
    stream = libc.fdopendir(fd)
    while True:
        row = libc.readdir(stream)
        if not row: break
        name = ctypes.string_at(ctypes.addressof(row.contents) + Entry.name.offset, row.contents.namlen)
        if name not in (b".", b".."): yield name, row.contents.type == 4
    libc.closedir(stream)
def remove(parent, name, whole):
    fd = os.open(name, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW, dir_fd=parent); own = os.dup(fd); rows = listing(fd)
    for child, folder in (list(rows) if whole else rows): remove(own, child, whole) if folder else os.unlink(child, dir_fd=own)
    os.close(own); os.rmdir(name, dir_fd=parent)
scratch, real = sys.argv[1:]; os.makedirs(scratch, exist_ok=True)
for whole in (False, True):
    for turn in range(3):
        tree = os.path.join(scratch, "tree"); shutil.rmtree(tree, ignore_errors=True)
        for r, ds, fs in os.walk(real):
            at = os.path.join(tree, os.path.relpath(r, real)); os.makedirs(at, exist_ok=True)
            for f in fs:
                if not f.startswith("._"): open(os.path.join(at, f), "w").close()
        many = len(os.listdir(tree)); parent = os.open(scratch, os.O_RDONLY)
        try: remove(parent, b"tree", whole); print("listed whole first" if whole else "in turns", "| entries", many, "| removed completely")
        except OSError as error: print("listed whole first" if whole else "in turns", "| entries", many, "|", error.strerror, "| left at the top:", sorted(os.listdir(tree)))
        os.close(parent)
shutil.rmtree(scratch, ignore_errors=True)

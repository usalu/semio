"""🕳️ Gives the free blocks of an idle, detached raw disk image back to the disk: punches every all-zero 1 MiB..4 KiB range of the file (the bytes read the same afterwards).
usage: image-punch.py <fixed.dmg>   (fill the free space of the mounted volume with zeros first, delete the filler, then detach)"""
import fcntl, os, struct, sys
F_PUNCHHOLE, SEEK_DATA, SEEK_HOLE, BIG, SMALL = 99, 4, 3, 1 << 20, 4096
path = sys.argv[1]; fd = os.open(path, os.O_RDWR); size = os.fstat(fd).st_size; before = os.fstat(fd).st_blocks
zero_big, zero_small = bytes(BIG), bytes(SMALL)
def punch(offset, length): fcntl.fcntl(fd, F_PUNCHHOLE, struct.pack("IIqq", 0, 0, offset, length))
at = 0
while at < size:
    try: at = os.lseek(fd, at, SEEK_DATA)
    except OSError: break
    end = min(os.lseek(fd, at, SEEK_HOLE), size); at -= at % SMALL
    start = None
    while at < end:
        chunk = os.pread(fd, BIG, at)
        if chunk == zero_big:
            start = at if start is None else start
        else:
            for i in range(0, len(chunk), SMALL):
                if chunk[i:i + SMALL] == zero_small: start = at + i if start is None else start
                elif start is not None: punch(start, at + i - start); start = None
        at += len(chunk)
    if start is not None and (at - start) >= SMALL: punch(start, (min(at, size) - start) // SMALL * SMALL)
os.fsync(fd); print("allocated MB:", before // 2048, "->", os.fstat(fd).st_blocks // 2048)

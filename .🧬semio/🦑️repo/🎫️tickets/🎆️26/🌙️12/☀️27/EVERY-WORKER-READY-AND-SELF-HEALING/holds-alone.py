"""🧊️ How many bytes a folder holds alone (blocks no clone or other file shares, ATTR_CMNEXT_PRIVATESIZE) against its blocks counted in full, on a macOS volume. Follows no links, stays on the device, reads only. Usage: holds-alone.py <seconds per folder> <folder>..."""
import ctypes,os,struct,sys,time
C=ctypes.CDLL('/usr/lib/libSystem.B.dylib',use_errno=True);A=struct.pack('=HHIIIII',5,0,0,0,0,0,8);L=ctypes.create_string_buffer(A,24);O=ctypes.create_string_buffer(16)
def alone(p):
    if C.getattrlist(os.fsencode(p),L,O,ctypes.c_size_t(16),ctypes.c_ulong(0x21))!=0:return None
    n,=struct.unpack_from('=I',O,0);return struct.unpack_from('=q',O,4)[0] if n>=12 else None
for root in sys.argv[2:]:
    end=time.time()+float(sys.argv[1]);full=own=n=unknown=0;dev=os.lstat(root).st_dev;stack=[root];cut=False
    while stack:
        if time.time()>end:cut=True;break
        try:it=list(os.scandir(stack.pop()))
        except OSError:unknown+=1;continue
        for e in it:
            try:s=e.stat(follow_symlinks=False)
            except OSError:unknown+=1;continue
            if s.st_dev!=dev:continue
            if e.is_dir(follow_symlinks=False):stack.append(e.path);continue
            if e.is_symlink():continue
            full+=s.st_blocks*512;n+=1;a=alone(e.path) if s.st_nlink==1 else 0
            if a is None:unknown+=1
            else:own+=a
    print(os.path.basename(root),f'files {n}, in full {full/2**30:.2f} GiB, alone {own/2**30:.2f} GiB, unread {unknown}','CUT SHORT' if cut else 'whole',flush=True)

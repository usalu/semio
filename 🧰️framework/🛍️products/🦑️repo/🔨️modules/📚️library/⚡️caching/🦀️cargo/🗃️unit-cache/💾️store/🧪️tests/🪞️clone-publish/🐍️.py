import ctypes,hashlib,json,os,stat,struct,sys

def clone_id(path):
    if sys.platform!="darwin":
        return None
    class AttrList(ctypes.Structure):
        _fields_=[("bitmapcount",ctypes.c_ushort),("reserved",ctypes.c_uint16),("commonattr",ctypes.c_uint32),("volattr",ctypes.c_uint32),("dirattr",ctypes.c_uint32),("fileattr",ctypes.c_uint32),("forkattr",ctypes.c_uint32)]
    request,buffer=AttrList(5,0,0,0,0,0,0x100),ctypes.create_string_buffer(64)
    if ctypes.CDLL(None,use_errno=True).getattrlist(os.fsencode(path),ctypes.byref(request),buffer,64,0x21):
        raise OSError(ctypes.get_errno(),path)
    return str(struct.unpack_from("<Q",buffer,4)[0])

def facts(path):
    with open(path,"rb") as handle:
        digest=hashlib.sha256(handle.read()).hexdigest()
    found=os.stat(path)
    return {"sha256":digest,"cloneId":clone_id(path),"inode":str(found.st_ino),"mode":stat.S_IMODE(found.st_mode),"mtimeNs":str(found.st_mtime_ns)}

print(json.dumps([facts(path) for path in sys.argv[1:]]))

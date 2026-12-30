import ctypes,hashlib,json,os,struct,sys

system=ctypes.CDLL(None,use_errno=True)
library=ctypes.CDLL("/usr/lib/libcompression.dylib")
library.compression_decode_buffer.restype=ctypes.c_size_t
library.compression_decode_buffer.argtypes=[ctypes.c_char_p,ctypes.c_size_t,ctypes.c_char_p,ctypes.c_size_t,ctypes.c_void_p,ctypes.c_int]

def attribute(path,name):
    room=ctypes.create_string_buffer(1<<16)
    length=system.getxattr(os.fsencode(path),name,room,ctypes.c_size_t(len(room)),0,0x20)
    return room.raw[:length] if length>=0 else None

def content(path):
    """🐍️ Unpacks the file from its attribute and its resource fork, without asking the system for the plain bytes."""
    header=attribute(path,b"com.apple.decmpfs")
    if header is None:
        return "plain",open(path,"rb").read()
    magic,kind,size=struct.unpack("<IIQ",header)
    assert (magic,kind)==(0x636d7066,12)
    fork=open(path+"/..namedfork/rsrc","rb").read()
    count=(size+65535)//65536
    table=struct.unpack_from(f"<{count+1}I",fork)
    assert table[0]==4*(count+1) and table[-1]==len(fork)
    parts=[]
    for index in range(count):
        piece=fork[table[index]:table[index+1]];expected=min(65536,size-65536*index)
        if piece[:1]==b"\xff" and len(piece)==expected+1:
            parts.append(piece[1:]);continue
        room=ctypes.create_string_buffer(expected+1)
        assert library.compression_decode_buffer(room,expected+1,piece,len(piece),None,0x801)==expected
        parts.append(room.raw[:expected])
    return "compressed",b"".join(parts)

rows=[]
for path in json.load(sys.stdin):
    form,data=content(path);info=os.stat(path)
    rows.append({"form":form,"sha256":hashlib.sha256(data).hexdigest(),"bytes":len(data),"flag":bool(info.st_flags&0x20),"held":info.st_blocks*512})
json.dump(rows,sys.stdout)

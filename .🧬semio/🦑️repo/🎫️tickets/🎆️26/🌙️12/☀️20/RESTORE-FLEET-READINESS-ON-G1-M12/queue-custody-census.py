"""🗃️ Inventory queued rows in a checksum-pinned preserved replica checkpoint."""

from collections import Counter
import hashlib
import json
import mmap
import os
from pathlib import Path
import re
import stat
import struct
import sys

HEADER = 96
MAX_NUMBER = 9007199254740991
ORIGIN = re.compile(r"[a-z0-9][a-z0-9-]{0,39}\Z")
PART = struct.Struct("<24sQ")
WIDTHS = {"flags":1,"ms":8,"counter":4,"origin":2,"bytes":8,"sha":32}
FORMATS = {"ms":"<d","counter":"<I","origin":"<H","bytes":"<d"}


def identity(info):
    """🔏 Bind observed size and timestamps to a physical file."""
    return info.st_dev,info.st_ino,info.st_mode,info.st_size,info.st_mtime_ns,info.st_ctime_ns


def integer(value, maximum=MAX_NUMBER):
    """🔢 Accept only a finite nonnegative integer within the column contract."""
    if not 0 <= value <= maximum or int(value) != value:
        raise ValueError("out-of-range column value")
    return int(value)


def contents(data):
    """📚 Decode the bounded checkpoint directory and validate its coverage."""
    magic,version,generation,paths,files,count,parts,payload=struct.unpack_from("<8sIIIIIIQ",data)
    if magic!=b"SEMIOSNP" or version!=1 or not 1<=parts<=256 or paths>5_000_000 or files>paths or not count<=min(150_000,paths) or payload!=len(data)-HEADER:
        raise ValueError("checkpoint header or census limit")
    if hashlib.sha256(data[:72]).digest()[:8]!=data[72:80] or any(data[80:HEADER]):
        raise ValueError("checkpoint header digest")
    cursor=HEADER+parts*PART.size
    sections={}
    for index in range(parts):
        field,size=PART.unpack_from(data,HEADER+index*PART.size)
        name=field.split(b"\0",1)[0].decode("ascii")
        if not name or name in sections or cursor+size>len(data):
            raise ValueError("checkpoint part layout")
        sections[name]=(cursor,size)
        cursor+=size
    if cursor!=len(data):
        raise ValueError("checkpoint part coverage")
    return generation,paths,count,sections


def targets(data, section, paths):
    """🔗 Index stored symbolic-link targets without dereferencing any path."""
    offset,size=section
    if size>16*1024*1024:
        raise ValueError("target column limit")
    end=offset+size
    output={}
    while offset<end:
        if offset+8>end:
            raise ValueError("short target record")
        ident,length=struct.unpack_from("<II",data,offset)
        offset+=8
        if ident>=paths or ident in output or not 0<length<=65535 or offset+length>end:
            raise ValueError("invalid target record")
        output[ident]=data[offset:offset+length].decode("utf8")
        offset+=length
    return output


def decode(data, origin_id, full_digest):
    """🧾 Compare every queued winner with its persisted local register row."""
    generation,paths,count,sections=contents(data)
    if sections["meta"][1]<24:
        raise ValueError("short checkpoint metadata")
    files=integer(struct.unpack_from("<d",data,sections["meta"][0]+16)[0],paths)
    for name,width in {"book.starts":8,"book.lengths":2}.items():
        if sections[name][1]!=paths*width:
            raise ValueError("path book size")
    if sections["queue.ids"][1]!=count*4:
        raise ValueError("queue indices size")
    for table,n in [("files",files),("queue",count)]:
        for name,width in WIDTHS.items():
            if sections[table+"."+name][1]!=n*width:
                raise ValueError("table column size")
    o,size=sections["origins"]
    if size>1024*1024:
        raise ValueError("origin table limit")
    origins=data[o:o+size].decode("utf8").split("\n") if size else []
    if any(ORIGIN.fullmatch(origin) is None for origin in origins) or len(set(origins))!=len(origins):
        raise ValueError("invalid origin table")
    links={table:targets(data,sections[table+".targets"],paths) for table in ("queue","files")}

    def row(table,index,ident):
        flag=data[sections[table+".flags"][0]+index]
        if not flag&1:
            return None
        op=(flag>>1)&3
        if op==0:
            raise ValueError("invalid operation flag")
        values={column:struct.unpack_from(fmt,data,sections[table+"."+column][0]+index*WIDTHS[column])[0] for column,fmt in FORMATS.items() if op==1 or column!="bytes"}
        ms=integer(values["ms"],9_999_999_999_999)
        counter=integer(values["counter"],999_999)
        if values["origin"]>=len(origins):
            raise ValueError("unknown row origin")
        origin=origins[values["origin"]]
        hlc=f"{ms:013d}-{counter:06d}-{origin}"
        if op==1:
            start=sections[table+".sha"][0]+index*32
            return hlc,origin,("put",data[start:start+32].hex(),integer(values["bytes"]),bool(flag&8))
        if op==3:
            return hlc,origin,("link",links[table][ident])
        return hlc,origin,("delete",)

    operations,register,put_origins,local_ops=Counter(),Counter(),Counter(),Counter()
    puts,rows,seen,seen_paths={},[],set(),set()
    start_base=sections["book.starts"][0]
    length_base=sections["book.lengths"][0]
    page_base,page_bytes=sections["book.pages"]
    put_bytes=0
    for index in range(count):
        ident=struct.unpack_from("<i",data,sections["queue.ids"][0]+index*4)[0]
        if not 0<=ident<paths or ident in seen:
            raise ValueError("invalid or duplicate queued path ID")
        seen.add(ident)
        start=integer(struct.unpack_from("<d",data,start_base+ident*8)[0],page_bytes)
        length=struct.unpack_from("<H",data,length_base+ident*2)[0]
        if not length or start+length>page_bytes or start%(1<<20)+length>1<<20:
            raise ValueError("queued path is outside its path-book page")
        path=data[page_base+start:page_base+start+length].decode("utf8")
        if path in seen_paths:
            raise ValueError("duplicate queued path")
        seen_paths.add(path)
        queued=row("queue",index,ident)
        if queued is None:
            raise ValueError("queue lists an inactive row")
        local=row("files",ident,ident) if ident<files else None
        hlc,origin,operation=queued
        relationship=("absent" if local is None else "same" if local==queued else "same-content-different-clock" if local[2]==operation else "different")
        register[relationship]+=1
        operations[operation[0]]+=1
        if origin==origin_id:
            local_ops[operation[0]]+=1
        item={"path":path,"hlc":hlc,"origin":origin,"operation":operation,"register":relationship}
        if local is not None:
            item["localHlc"],_,item["localOperation"]=local
        rows.append(item)
        if operation[0]=="put":
            _,digest,size,_=operation
            if digest not in puts:
                puts[digest]={"bytes":size,"rows":0,"localOriginRows":0}
            if puts[digest]["bytes"]!=size:
                raise ValueError("inconsistent queued blob length")
            puts[digest]["rows"]+=1
            puts[digest]["localOriginRows"]+=origin==origin_id
            put_origins[origin]+=1
            put_bytes+=size
    summary={"checkpointSha256":full_digest,"payloadSha256":data[40:72].hex(),"generation":generation,"rows":count,"operations":dict(operations),"register":dict(register),"putOrigins":dict(put_origins),"localOrigin":origin_id,"localOriginOperations":dict(local_ops),"uniquePuts":len(puts),"putRowBytes":put_bytes,"uniquePutBytes":sum(row["bytes"] for row in puts.values())}
    return summary,rows,puts


def census(path, expected_digest, origin):
    """🧊 Read only a digest-pinned checkpoint with an empty, stable WAL."""
    wal=path.with_name("state.wal")
    wal_info=identity(wal.lstat())
    if not stat.S_ISREG(wal_info[2]) or wal_info[3]!=0:
        raise ValueError("queue census requires empty WAL")
    fd=os.open(path,os.O_RDONLY|getattr(os,"O_NOFOLLOW",0))
    with os.fdopen(fd,"rb") as stream:
        original=identity(os.fstat(stream.fileno()))
        if not stat.S_ISREG(original[2]) or not HEADER<=original[3]<=300*1024*1024 or original!=identity(path.lstat()):
            raise ValueError("checkpoint custody precondition")
        with mmap.mmap(stream.fileno(),0,access=mmap.ACCESS_READ) as data:
            full=hashlib.sha256(data).hexdigest()
            view=memoryview(data)
            try:
                payload=hashlib.sha256(view[HEADER:]).digest()
            finally:
                view.release()
            if full!=expected_digest or payload!=data[40:72]:
                raise ValueError("checkpoint custody digest")
            result=decode(data,origin,full)
        if original!=identity(os.fstat(stream.fileno())) or original!=identity(path.lstat()) or wal_info!=identity(wal.lstat()):
            raise ValueError("checkpoint or WAL changed")
    return result


def main():
    """📦 Save queue evidence under an exclusive ticket scratch directory."""
    file,digest,origin,output=sys.argv[1:]
    summary,rows,puts=census(Path(file),digest,origin)
    output=Path(output)
    output.mkdir()
    with (output/"rows.jsonl").open("x") as f:
        for row in rows:
            f.write(json.dumps(row,separators=(",",":"),ensure_ascii=False)+"\n")
    with (output/"puts.json").open("x") as f:
        json.dump(puts,f,separators=(",",":"))
    with (output/"summary.json").open("x") as f:
        json.dump(summary,f,indent=2)
    print(json.dumps(summary))


if __name__=="__main__":
    main()

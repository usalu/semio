from pathlib import Path
import sys,mmap,os

def leb(n):
    out=bytearray()
    while n>=128:
        out.append((n&127)|128)
        n>>=7
    out.append(n)
    return out

source=Path(sys.argv[1])
dest=Path(sys.argv[2])
tmp=dest.with_suffix('.pending')
with source.open('rb') as f,mmap.mmap(f.fileno(),0,access=mmap.ACCESS_READ) as b,tmp.open('wb') as out:
    def size():
        n=i=0
        while True:
            v=b.read_byte()
            n|=(v&127)<<i
            if v<128:return n
            i+=7
    def sections(end,core):
        start=b.tell()
        assert b.read(8)==(b'\0asm\1\0\0\0' if core else b'\0asm\r\0\1\0')
        yield memoryview(b)[start:start+8]
        while b.tell()<end:
            start=b.tell()
            kind=b.read_byte()
            length=size()
            stop=b.tell()+length
            assert stop<=end
            if not core and kind==1:
                parts=list(sections(stop,True))
                yield bytes([1])+leb(sum(map(len,parts)))
                yield from parts
            elif not (core and not kind and b.read(size()).startswith((b'name',b'.debug_'))):
                yield memoryview(b)[start:stop]
            b.seek(stop)
    out.writelines(sections(len(b),False))
tmp.replace(dest)
print(dest.name,dest.stat().st_size)

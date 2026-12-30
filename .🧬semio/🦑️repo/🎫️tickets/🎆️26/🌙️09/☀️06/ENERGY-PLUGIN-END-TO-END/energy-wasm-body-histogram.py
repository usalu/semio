"""📏 Read a retained Wasm's code body length distribution without decoding instructions."""
import json,sys
from pathlib import Path

def leb(f):
    n=0
    for shift in range(0,35,7):
        b=f.read(1)
        if not b: raise ValueError('truncated LEB')
        n|=(b[0]&127)<<shift
        if b[0]<128: return n
    raise ValueError('LEB too long')

def main():
    p=Path(sys.argv[1]);sizes=[]
    with p.open('rb') as f:
        assert f.read(8)==b'\0asm\1\0\0\0'
        while True:
            tag=f.read(1)
            if not tag: break
            length=leb(f);end=f.tell()+length
            if tag[0]==10:
                count=leb(f)
                for _ in range(count):
                    size=leb(f);sizes.append(size);f.seek(size,1)
                assert f.tell()==end
                break
            f.seek(end)
    sizes.sort(reverse=True)
    print(json.dumps({'file':str(p),'file_bytes':p.stat().st_size,'functions':len(sizes),'body_bytes':sum(sizes),'top_10_bytes':sum(sizes[:10]),'top_100_bytes':sum(sizes[:100]),'top_1000_bytes':sum(sizes[:1000]),'max_body_bytes':sizes[0] if sizes else 0,'bodies_over_1MiB':sum(x>=1048576 for x in sizes)},indent=2))
if __name__=='__main__':main()

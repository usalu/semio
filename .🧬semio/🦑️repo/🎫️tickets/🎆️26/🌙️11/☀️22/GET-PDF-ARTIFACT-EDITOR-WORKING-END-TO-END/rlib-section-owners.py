"""Lists which archive members carry a wit-bindgen encoded world and whether they are LLVM bitcode or wasm objects."""
import sys,pathlib,re
def members(b):
    names=b'';o=8
    while o+60<=len(b):
        h=b[o:o+60];n=h[:16].decode().strip();s=int(h[48:58]);d=b[o+60:o+60+s];o+=60+s+(s&1)
        if n=='//':names=d;continue
        if n.startswith('/') and n[1:].isdigit():i=int(n[1:]);n=names[i:names.index(b'\n',i)].decode()
        elif n.startswith('#1/'):k=int(n[3:]);n=d[:k].rstrip(b'\0').decode();d=d[k:]
        yield n,d
for p in sys.argv[1:]:
    print(p[-110:])
    for n,d in members(pathlib.Path(p).read_bytes()):
        w=len(re.findall(rb'encoded world',d));k='bitcode' if d[:2]==b'BC' else 'wasm' if d[:4]==b'\0asm' else 'other'
        print('  ',k,len(d),'encoded-world strings',w,'magic',d[8:].count(b'\0asm\x0d\0\x01\0'),n[-60:])

"""🔬️ Sums the Mach-O sections and string tables of rlibs. Usage: obj.py <rlib>..."""
import sys,struct,collections
def members(data):
    off=8
    while off+60<=len(data):
        h=data[off:off+60]; size=int(h[48:58]); name=h[:16].rstrip()
        start=off+60; n=size
        if name.startswith(b'#1/'):
            l=int(name[3:]); start+=l; n-=l
        yield data[start:start+n]
        off+=60+size+(size&1)
tot=collections.Counter()
for path in sys.argv[1:]:
    d=open(path,'rb').read()
    for m in members(d):
        if m[:4]!=b'\xcf\xfa\xed\xfe': tot['non-macho']+=len(m); continue
        ncmds=struct.unpack_from('<I',m,16)[0]; o=32
        for _ in range(ncmds):
            cmd,sz=struct.unpack_from('<II',m,o)
            if cmd==0x19:
                nsects=struct.unpack_from('<I',m,o+64)[0]
                for i in range(nsects):
                    s=o+72+80*i
                    sect=m[s:s+16].rstrip(b'\0').decode(); seg=m[s+16:s+32].rstrip(b'\0').decode()
                    size=struct.unpack_from('<Q',m,s+40)[0]; nreloc=struct.unpack_from('<I',m,s+60)[0]
                    tot['__DWARF' if seg=='__DWARF' else sect]+=size
                    tot['relocations(dwarf)' if seg=='__DWARF' else 'relocations']+=nreloc*8
            elif cmd==2:
                symoff,nsyms,stroff,strsize=struct.unpack_from('<IIII',m,o+8)
                tot['symtab']+=nsyms*16; tot['strtab(symbol names)']+=strsize
            o+=sz
for k,v in tot.most_common(12): print(f'   {v/2**20:8.1f} MB {k}')

# Writes the declaration of the fonts that load on demand (JSON and its Rust table) from the font file itself.
# Run from the repository root: python3 -I -B "<ticket>/on-demand-font-coverage.py" <chunk tree root of the file, as ByteTreeJob computes it>
import json,struct,sys,os
FILE="🧰️framework/🛍️products/📓️print/🖼️assets/🔤️font/🌏️noto-sans-cjk-sc/🌏️NotoSansCJKsc-Regular.otf"
OUT="🧰️framework/🔨️modules/◻️2d/📝️text/🔤️font/📇️catalog/⏬️on-demand/"
b=open(FILE,'rb').read();u=lambda o:struct.unpack('>H',b[o:o+2])[0];U=lambda o:struct.unpack('>I',b[o:o+4])[0]
tables={b[12+k*16:16+k*16]:U(20+k*16) for k in range(u(4))};c=tables[b'cmap'];found=set()
for k in range(u(c+2)):
    o=c+U(c+8+k*8)
    if u(o)==12:
        for n in range(U(o+12)):
            a,z,g=U(o+16+12*n),U(o+20+12*n),U(o+24+12*n);found.update(x for x in range(a,z+1) if g+x-a)
    elif u(o)==4:
        n=u(o+6)//2
        for s in range(n):
            z=u(o+14+2*s);a=u(o+16+2*n+2*s);d=u(o+16+4*n+2*s);r=u(o+16+6*n+2*s)
            for x in range(a,min(z,0xfffe)+1):
                if r==0: g=(x+d)&0xffff
                else:
                    g=u(o+16+6*n+2*s+r+2*(x-a)); g=(g+d)&0xffff if g else 0
                if g: found.add(x)
ranges=[]
for x in sorted(found):
    if ranges and x==ranges[-1][1]+1: ranges[-1][1]=x
    else: ranges.append([x,x])
os.makedirs(OUT+"📊️coverage",exist_ok=True)
head={"family":"Noto Sans CJK SC","file":FILE,"byteSize":len(b),"root":sys.argv[1],"licence":"SIL Open Font License 1.1"}
open(OUT+"🔣️.json","w",encoding="utf-8").write('{"fonts":[{'+",".join(f"{json.dumps(k)}:{json.dumps(v,ensure_ascii=False)}" for k,v in head.items())+',\n"coverage":'+json.dumps(ranges,separators=(",",":"))+"}]}\n")
open(OUT+"📊️coverage/🦀️.rs","w",encoding="utf-8").write("//! 📊️ Code points of the on-demand fonts, written from the files by the ticket's generator.\n\n/// 🌏️ Ranges Noto Sans CJK SC maps.\npub const NOTO_SANS_CJK_SC: &[(u32, u32)] = &["+",".join(f"(0x{a:x},0x{z:x})" for a,z in ranges)+"];\n")
print(len(ranges),len(found),len(b))

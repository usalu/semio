import zlib,struct,random,math
def png(path,w,h,alpha=False):
    random.seed(7)
    noise=bytes(random.getrandbits(8) for _ in range(1<<16))
    rows=bytearray()
    base=bytearray(w*3)
    for x in range(w):
        base[3*x]=x*255//w;base[3*x+1]=int(127+120*math.sin(x/97));base[3*x+2]=(x//16*31)&255
    for y in range(h):
        rows.append(0)
        off=(y*7919)%(len(noise)-w*3) if w*3<len(noise) else 0
        n=(noise*((w*3)//len(noise)+2))[off:off+w*3]
        row=bytes((b+(y*255//h)+(c>>6))&255 for b,c in zip(base,n));rows+=b''.join(row[3*i:3*i+3]+bytes([255-(i+y)%7]) for i in range(w)) if alpha else row
    def chunk(t,d): return struct.pack('>I',len(d))+t+d+struct.pack('>I',zlib.crc32(t+d))
    open(path,'wb').write(b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',struct.pack('>IIBBBBB',w,h,8,6 if alpha else 2,0,0,0))+chunk(b'IDAT',zlib.compress(bytes(rows),6))+chunk(b'IEND',b''))
png('p6.png',3000,2000);png('p12.png',4000,3000);png('p12a.png',4000,3000,True)

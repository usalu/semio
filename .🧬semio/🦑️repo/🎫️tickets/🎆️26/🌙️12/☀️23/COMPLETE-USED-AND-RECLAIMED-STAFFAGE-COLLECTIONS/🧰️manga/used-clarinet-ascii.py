"""🔎️ Prints a region of a PNG as characters: ascii.py file x0 y0 x1 y1."""
import sys,zlib,struct
def read(path):
    d=open(path,"rb").read(); p=8; idat=b""
    while p<len(d):
        n,t=struct.unpack(">I4s",d[p:p+8]); c=d[p+8:p+8+n]; p+=12+n
        if t==b"IHDR": w,h,bd,ct=struct.unpack(">IIBB",c[:10])
        elif t==b"IDAT": idat+=c
    ch={0:1,2:3,4:2,6:4}[ct]; raw=zlib.decompress(idat); rows=[]; prev=bytearray(w*ch); q=0
    for y in range(h):
        f=raw[q]; line=bytearray(raw[q+1:q+1+w*ch]); q+=1+w*ch
        for i in range(len(line)):
            a=line[i-ch] if i>=ch else 0; b=prev[i]; c2=prev[i-ch] if i>=ch else 0
            if f==1: line[i]=(line[i]+a)&255
            elif f==2: line[i]=(line[i]+b)&255
            elif f==3: line[i]=(line[i]+(a+b)//2)&255
            elif f==4:
                pa,pb,pc=abs(b-c2),abs(a-c2),abs(a+b-2*c2); line[i]=(line[i]+(a if pa<=pb and pa<=pc else b if pb<=pc else c2))&255
        rows.append(line); prev=line
    return w,h,ch,rows
w,h,ch,rows=read(sys.argv[1]); x0,y0,x1,y1=map(int,sys.argv[2:6])
for y in range(y0,y1):
    print("".join("#" if rows[y][x*ch]<90 else "+" if rows[y][x*ch]<200 else "." for x in range(x0,x1)))

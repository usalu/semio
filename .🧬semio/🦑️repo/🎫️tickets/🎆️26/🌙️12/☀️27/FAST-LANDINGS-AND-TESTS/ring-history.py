#!/usr/bin/env python3
"""📈️ ring-history.py <mac> names | <mac> <series>[,<series>…] <from HH:MM> [<minutes per row>]: reads the metric book each machine keeps itself (`metrics/t*.ring`, the coarsest tier that holds the time) and prints the mean per row. Reads the store only.
@see 🌡️resources/🟨️.mjs, whose format this is"""
import os,struct,sys,time
R="/Users/Shared/semio-store/v1/origins/"
def ring(mac,tier):
    b=open(f"{R}{mac}/metrics/t{tier}.ring","rb").read();assert b[:4]==b"SMRG"
    _,step,slots,series,nb,sb,off=struct.unpack_from("<7I",b,4);return b,step,slots,b[64:64+nb].decode().split("\n")[:series],sb,off
def rows(mac,wanted,since):
    for tier in(0,1,2):
        b,step,slots,names,sb,off=ring(mac,tier)
        if time.time()-step*slots/1000<=since or tier==2:break
    out=[]
    for i in range(slots):
        at=off+i*sb;ms=struct.unpack_from("<Q",b,at)[0]
        if ms/1000<since:continue
        v=[]
        for w in wanted:
            n,_,_,s,_=struct.unpack_from("<Idddd",b,at+8+names.index(w)*36);v.append(s/n if n else None)
        out.append((ms/1000,v))
    return step,sorted(out)
if __name__=="__main__":
    if sys.argv[2]=="names":
        for t in(0,1,2):_,step,slots,names,_,_=ring(sys.argv[1],t);print("tier",t,"step",step/1000,"s, holds",round(step*slots/3.6e6,1),"h")
        print(" ".join(names));sys.exit()
    w=sys.argv[2].split(",");since=time.mktime(time.strptime(time.strftime("%Y-%m-%d ")+sys.argv[3],"%Y-%m-%d %H:%M"));per=60*int(sys.argv[4]) if len(sys.argv)>4 else 1800;step,o=rows(sys.argv[1],w,since);g={}
    for t,v in o:g.setdefault(int((t-since)//per),[]).append(v)
    print("from   ",*w)
    for k,vs in sorted(g.items()):print(time.strftime("%H:%M",time.localtime(since+k*per)),*[(f"{sum(x)/len(x):.1f}" if (x:=[v[i] for v in vs if v[i] is not None]) else "-") for i in range(len(w))],sep="\t")

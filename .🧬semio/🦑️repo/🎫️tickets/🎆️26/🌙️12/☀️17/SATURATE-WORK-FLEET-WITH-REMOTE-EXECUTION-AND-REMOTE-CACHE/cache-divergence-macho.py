"""Names what differs between the kept and refused Mach-O outputs of the stored unit divergences."""
import json,sys,struct,collections,datetime
root=sys.argv[1]
def parse(d):
    if d[:4]!=b"\xcf\xfa\xed\xfe": return None
    n=struct.unpack_from("<I",d,16)[0];o=32;r={};secs={}
    for _ in range(n):
        c,s=struct.unpack_from("<II",d,o)
        if c==0x19:
            ns=struct.unpack_from("<I",d,o+64)[0]
            for i in range(ns):
                p=o+72+80*i;name=d[p:p+16].rstrip(b"\0").decode();seg=d[p+16:p+32].rstrip(b"\0").decode()
                size=struct.unpack_from("<Q",d,p+40)[0];off=struct.unpack_from("<I",d,p+48)[0]
                secs[seg+"."+name]=d[off:off+size] if off else size
        elif c==0x1b: r["uuid"]=d[o+8:o+24].hex()
        elif c==0x32:
            plat,minos,sdk,nt=struct.unpack_from("<IIII",d,o+8);v=lambda x:f"{x>>16}.{x>>8&255}.{x&255}"
            r["minos"]=v(minos);r["sdk"]=v(sdk);r["tools"]=[(t,v(x)) for t,x in (struct.unpack_from("<II",d,o+24+8*i) for i in range(nt))]
        elif c==0xc: r.setdefault("dylibs",[]).append((d[o+24:o+s].rstrip(b"\0").decode(),struct.unpack_from("<I",d,o+16)[0]))
        o+=s
    r["sections"]=secs;return r
for e in sorted(json.load(open(root+"/list.json"))["evidence"],key=lambda e:e["atMs"]):
    if e["sort"]!="unit": continue
    for f in e["files"]:
        if f["side"]!="kept" or not f["name"][5:].isdigit(): continue
        try: a=open(f"{root}/{e['id']}/{f['name']}","rb").read();b=open(f"{root}/{e['id']}/{f['name'].replace('kept','refused')}","rb").read()
        except OSError: continue
        x,y=parse(a),parse(b)
        if not x or not y: continue
        keys=[k for k in ("minos","sdk","tools","dylibs") if x.get(k)!=y.get(k)]
        s=sorted(k for k in set(x["sections"])|set(y["sections"]) if x["sections"].get(k)!=y["sections"].get(k))
        print(datetime.datetime.fromtimestamp(e["atMs"]/1000).strftime("%d %H:%M"),e["keptOrigin"],e["refusedOrigin"],f["path"].split("/")[-1].replace("@@semio-extra@@",""),len(a),len(b),"| sdk",x.get("sdk"),y.get("sdk"),"| ld",x.get("tools",[(0,0)])[0][1],y.get("tools",[(0,0)])[0][1],"| header:",keys,"| sections:",[k.split(".")[1] for k in s])

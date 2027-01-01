import sys
def members(d):
    o=8;names=b""
    while o<len(d):
        h=d[o:o+60];n=h[:16].decode().strip();size=int(h[48:58]);b=o+60;skip=0
        if n.startswith("#1/"):skip=int(n[3:]);name=d[b:b+skip].rstrip(b"\0").decode()
        elif n=="//":names=d[b:b+size];name=n
        elif n.startswith("/") and n[1:].isdigit():i=int(n[1:]);name=names[i:].split(b"\n")[0].rstrip(b"/").decode()
        else:name=n.rstrip("/")
        yield name,b+skip,size-skip
        o=b+size+(size&1)
if __name__=="__main__":
    for p in sys.argv[1:]:
        d=open(p,"rb").read()
        if d[:8]==b"!<arch>\n":
            m=[(n,s) for n,_,s in members(d)];print(p[-62:-50],len(d),len(m),"members",[x for x in m if x[0].endswith((".o",".rcgu.o"))][:1],max(s for _,s in m))
        else:print(p[-62:-50],len(d),d[:16])

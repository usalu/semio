import struct,sys,glob,os,json
def read(path):
    b=open(path,"rb").read()
    magic,ver,tier,bucket,count,mcount,idsb,rowb,doff=struct.unpack_from("<4sHHIIIIII",b,0)
    head=struct.unpack_from("<Q",b,40)[0]
    ids=b[64:64+idsb].rstrip(b"\0").decode().split("\n")
    rows={}
    for i in range(count):
        o=doff+i*rowb
        s=struct.unpack_from("<Q",b,o)[0]; t=struct.unpack_from("<Q",b,o+rowb-8)[0]
        if s==0 or s!=t or (s//bucket)%count!=i: continue
        slots={}
        for m in range(mcount):
            c,mn,mx,sm,la=struct.unpack_from("<Idddd",b,o+8+m*36)
            if c: slots[ids[m]]=(c,mn,mx,sm,la)
        rows[s]=slots
    return ids,rows,bucket,head
if __name__=="__main__":
    ids,rows,bucket,head=read(sys.argv[1]);print(len(ids));print("\n".join(i for i in ids if "offload" in i or "load" in i or "cpu" in i))

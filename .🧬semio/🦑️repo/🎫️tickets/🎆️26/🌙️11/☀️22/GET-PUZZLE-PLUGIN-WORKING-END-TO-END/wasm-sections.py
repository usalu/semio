"""📐 Lists the section sizes of WebAssembly files: wasm-sections.py FILE..."""
import mmap, sys
names={0:"custom",1:"type",2:"import",3:"function",4:"table",5:"memory",6:"global",7:"export",8:"start",9:"element",10:"code",11:"data",12:"datacount",13:"tag"}
def uint(data,at):
    value=shift=0
    while True:
        byte=data[at]; at+=1; value|=(byte&127)<<shift
        if byte<128: return value,at
        shift+=7
for path in sys.argv[1:]:
    with open(path,"rb") as file:
        data=mmap.mmap(file.fileno(),0,access=mmap.ACCESS_READ); at=8; rows=[]
        while at<len(data):
            kind=data[at]; size,body=uint(data,at+1); label=names.get(kind,str(kind))
            if kind==0:
                count,name=uint(data,body); label="custom "+data[name:name+count].decode()
            elif kind in (3,7,10,11): label+=f" ({uint(data,body)[0]} entries)"
            rows.append((size,label)); at=body+size
        print(path.split("generated/")[-1],len(data),"complete" if at==len(data) else "TRUNCATED")
        for size,label in sorted(rows,reverse=True)[:8]: print(f"  {size/1e6:9.1f} MB  {label}")

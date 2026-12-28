"""👁️ Records what a harmless run must leave alone in the live cache: the anchors, receipts and folder identities of the store partitions and the names in `.cache/b` and `.cache/b/r`. Read only. Usage, from the checkout root: python3 -I live-state-witness.py <file>; with a second file it compares the two."""
import hashlib,json,os,sys,time
def digest(path):
    try:return hashlib.sha256(open(path,"rb").read()).hexdigest()[:16]
    except OSError as error:return type(error).__name__
def identity(path):
    try:row=os.lstat(path);return[row.st_dev,row.st_ino,oct(row.st_mode)]
    except OSError as error:return type(error).__name__
def names(path):
    try:return sorted(os.listdir(path))
    except OSError as error:return type(error).__name__
base=".cache/b"
def witness():
    row={"names of b":names(base)}
    for part in("p","d","o","r"):
        root=base+"/"+part;row[part+" folder"]=identity(root);row[part+" names"]=names(root)
        for name in("fixed.dir","image.json"):row[part+" "+name]=[identity(root+"/"+name),digest(root+"/"+name)]
        for name in("m","v"):row[part+" "+name]=identity(root+"/"+name)
    row["p m names"]=names(base+"/p/m")
    for path in("p/m/fleet","p/m/fleet/cache-server","p/m/fleet/cache-server/v1","r/m/u","r/m/u/l","r/m/cargo"):row[path]=identity(base+"/"+path)
    index=names(base+"/p/m/fleet/cache-server/v1");row["index names"]=[n for n in index if not n.endswith((".tmp","-wal","-shm",".lock"))] if isinstance(index,list) else index
    row["r m names"]=names(base+"/r/m");return row
if len(sys.argv)==2:
    json.dump({"at":time.strftime("%H:%M:%S"),"row":witness()},open(sys.argv[1],"w"),ensure_ascii=False,indent=1);print("recorded",time.strftime("%H:%M:%S"))
else:
    a,b=[json.load(open(p)) for p in sys.argv[1:]];d=[k for k in b["row"] if a["row"].get(k,b["row"][k])!=b["row"][k]];print(a["at"],b["at"],"unchanged" if not d else "CHANGED")
    for k in d:print(" ",k,a["row"].get(k),"->",b["row"][k])

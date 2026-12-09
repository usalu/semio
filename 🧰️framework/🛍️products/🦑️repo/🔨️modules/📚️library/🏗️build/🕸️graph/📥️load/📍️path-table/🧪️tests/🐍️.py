"""📍️ Independent oracle of the memo path table: encodes a list of rows the documented way (directory table of `[parent, name]`, row `[kind, directory, name, fact]`) and decodes it again with plain Python, so the TypeScript codec is compared with a second implementation byte for byte on the stored text and row for row on the decoded rows."""
import json,sys
rows=json.load(sys.stdin)
numbers={};entries=[]
def intern(directory):
    if directory in numbers: return numbers[directory]
    cut=directory.rfind("/")
    parent=-1 if cut<=0 else intern(directory[:cut])
    entries.append([parent,directory[cut+1:]]);numbers[directory]=len(entries)-1
    return numbers[directory]
def plain(row):
    if not isinstance(row,dict) or list(row.keys())!=["kind","path","fact"]: return False
    kind,path=row["kind"],row["path"]
    return isinstance(kind,str) and isinstance(path,str) and len(path)>1 and path[0]=="/" and path[-1]!="/" and "//" not in path
stored=[]
for row in rows:
    if plain(row):
        cut=row["path"].rfind("/")
        stored.append([row["kind"],-1 if cut==0 else intern(row["path"][:cut]),row["path"][cut+1:],row["fact"]])
    else: stored.append(row)
paths=[]
for parent,name in entries: paths.append((paths[parent] if parent>=0 else "")+"/"+name)
def restore(item):
    if isinstance(item,list):
        kind,directory,name,fact=item
        return {"kind":kind,"path":(paths[directory] if directory>=0 else "")+"/"+name,"fact":fact}
    return item
dump=lambda value:json.dumps(value,ensure_ascii=False,separators=(",",":"))
print(json.dumps({"table":dump(entries),"stored":dump(stored),"decoded":dump([restore(item) for item in stored])},ensure_ascii=False))

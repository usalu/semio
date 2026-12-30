"""Independent oracle of the journal index: plays the vectors with a sqlite table and byte offsets."""
import json,os,shutil,sqlite3,tempfile

HERE=os.path.dirname(os.path.abspath(__file__))
with open(os.path.join(HERE,"🧫️fixtures","📇️index.json"),encoding="utf8") as handle:
    VECTORS=json.load(handle)
NOW=VECTORS["nowMs"]


def hexed(letter):
    return None if letter is None else letter*64


def line(row):
    offset,origin,operation,path,sha,base=row
    event={"version":1,"hlc":f"{NOW+offset}-000000-{origin}","operation":operation,"path":path,"base":hexed(base)}
    if operation=="put":
        event.update(sha256=hexed(sha),bytes=1,executable=False,kind="file")
    return json.dumps(event,separators=(",",":"))


def apply(origins,write,step):
    file=os.path.join(origins,write["file"])
    os.makedirs(os.path.dirname(file),exist_ok=True)
    text=write.get("raw","")+"".join(line(row)+"\n" for row in write["lines"])
    if "torn" in write:
        text+=line(write["torn"])[:40]
    if write.get("replace"):
        with open(file+".tmp","w",encoding="utf8") as handle:
            handle.write(text)
        os.replace(file+".tmp",file)
    elif write.get("truncate"):
        os.truncate(file,0)
    else:
        with open(file,"a",encoding="utf8") as handle:
            handle.write(line(write["lines"][0])[40:]+"\n" if write.get("finish") else text)
    time=(NOW+step*1000-write.get("ageMs",0))/1000
    os.utime(file,(time,time))


def events_of(text):
    try:
        value=json.loads(text)
        return ([value],True) if value.get("version")==1 else ([],False)
    except ValueError:
        found=[]
        starts=[at for at in range(len(text)) if text.startswith('{"version":',at)]
        for number,start in enumerate(starts):
            try:
                found.append(json.loads(text[start:starts[number+1] if number+1<len(starts) else len(text)]))
            except ValueError:
                pass
        return found,True


class Index:
    def __init__(self,origins):
        self.origins=origins
        self.seen={}
        self.table=sqlite3.connect(":memory:")
        self.table.execute("create table put(path,hlc,origin,operation,sha,base)")

    def forget(self,origin):
        self.table.execute("delete from put where origin=?",(origin,))
        self.seen={key:value for key,value in self.seen.items() if key[0]!=origin}

    def read(self,origin):
        count,complete=0,True
        directory=os.path.join(self.origins,origin,"segments")
        for name in sorted(os.listdir(directory)):
            if name.startswith("._") or not name.endswith(".jsonl"):
                continue
            file=os.path.join(directory,name)
            info=os.stat(file)
            known=self.seen.get((origin,name))
            if known is None and info.st_mtime*1000<NOW-VECTORS["horizonMs"]-60000:
                continue
            with open(file,"rb") as handle:
                data=handle.read()
            if known and (known[0]!=info.st_ino or not data.startswith(known[1])):
                self.forget(origin)
                return self.read(origin)
            position=len(known[1]) if known else 0
            while b"\n" in data[position:]:
                end=data.index(b"\n",position)
                found,readable=events_of(data[position:end].decode("utf8"))
                if not readable:
                    complete=False
                    break
                for event in found:
                    self.table.execute("insert into put values(?,?,?,?,?,?)",(event["path"],event["hlc"],origin,event["operation"],event.get("sha256"),event["base"]))
                count+=len(found)
                position=end+1
            self.seen[(origin,name)]=(info.st_ino,data[:position])
        return count,complete

    def history(self,path):
        return [list(row) for row in self.table.execute("select hlc,origin,operation,sha,base from put where path=? order by hlc",(path,))]


def main():
    store=tempfile.mkdtemp(prefix="journal-index-oracle-")
    try:
        origins=os.path.join(store,"v1","origins")
        index=Index(origins)
        for number,step in enumerate(VECTORS["steps"]):
            for write in step["write"]:
                apply(origins,write,number)
            results=[index.read(origin) for origin in sorted(os.listdir(origins))]
            answer={"events":sum(count for count,_ in results),"complete":all(complete for _,complete in results)}
            assert answer==step["refresh"],(step["name"],answer)
            for path,rows in step["history"].items():
                expected=[[f"{NOW+offset}-000000-{origin}",origin,operation,hexed(sha),hexed(base)] for offset,origin,operation,sha,base in rows]
                assert index.history(path)==expected,(step["name"],path,index.history(path))
    finally:
        shutil.rmtree(store)


main()

from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from statistics import median
from time import perf_counter
from tempfile import TemporaryDirectory
import json

root = Path(__file__).parent / "🗑️generated"
root.mkdir(exist_ok=True)
with TemporaryDirectory(dir=root, prefix="idx-") as d:
    base = Path(d)
    days = base / "days"
    days.mkdir()
    for i in range(335):
        (days / f"{i:04d}").mkdir()
    index = base / "index.json"
    index.write_text(json.dumps({"version":4,"days":[{"date":[26,i//31,i%31],"dir":[2,1,0],"nodes":[],"tickets":[{"slug":f"{i}-{j}","title":"x"*120,"prompt":"p"*1200} for j in range(13)]} for i in range(335)]}))
    def decode():
        obj=json.loads(index.read_bytes())
        return len(obj["days"]),sum(len(d["tickets"]) for d in obj["days"])
    def enumerate_days():
        return tuple(sorted(x.name for x in days.iterdir() if x.is_dir()))
    def serial(): return decode(),enumerate_days()
    def overlap():
        with ThreadPoolExecutor(max_workers=1) as pool:
            task=pool.submit(enumerate_days)
            result=decode()
            return result,task.result()
    expected=serial()
    assert overlap()==expected
    values={"serial":[],"overlap":[]}
    for i in range(12):
        for name,fn in (("serial",serial),("overlap",overlap)) if i%2==0 else (("overlap",overlap),("serial",serial)):
            start=perf_counter(); got=fn(); values[name].append((perf_counter()-start)*1000)
            assert got==expected
    components={}
    for name,fn in (("decode",decode),("enumerate",enumerate_days)):
        samples=[]
        for _ in range(12):
            start=perf_counter(); fn(); samples.append((perf_counter()-start)*1000)
        components[name]=round(median(samples),2)
    print(json.dumps({"component_median_ms":components,"bytes":index.stat().st_size,"days":len(expected[1]),"tickets":expected[0][1],"samples":12,"median_ms":{k:round(median(v),2) for k,v in values.items()},"range_ms":{k:[round(min(v),2),round(max(v),2)] for k,v in values.items()}}))

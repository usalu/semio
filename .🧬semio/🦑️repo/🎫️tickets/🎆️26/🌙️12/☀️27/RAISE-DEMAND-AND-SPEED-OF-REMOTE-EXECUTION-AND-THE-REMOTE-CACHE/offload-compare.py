"""⏱️ Compares the phases of offloaded units before and after 5a8 on the hub, per unit and per uploaded blob, for similar units. Read only. Usage: python3 -I offload-compare.py"""
import collections,json,re,statistics as st,time
at=lambda text:time.mktime(time.strptime("2026-12-27 "+text,"%Y-%m-%d %H:%M"))*1000
WINDOWS={"before 5a8, 26 Dec 21:36 to 27 Dec 04:34":(at("00:00")-8640000,at("04:34")),"before, 07:00 to 10:45":(at("07:00"),at("10:45")),"after, from 10:58":(at("10:58"),9e15)}
rows=[json.loads(line) for line in open("/Users/ueli/Documents/semio/.cache/b/r/m/u/x/offload.jsonl",errors="replace") if line.strip().endswith("}")]
KEYS=("total","plan","upload","queue and execute","away from it","worker fetch","run","upload2","download and write")
def parse(row):
    found={}
    for match in re.finditer(r"([a-z ]+?) (\d+) ms",row["detail"]):
        key=match[1].strip();found[key+"2" if key in found else key]=int(match[2])
    return {**found,"total":row["milliseconds"],"blobs":row["bytesUploaded"],"MB":row["bytesShipped"]/2**20}
def show(name,runs):
    if not runs: return print(name,"no runs")
    print(f"## {name}: {len(runs)} runs, blobs p50 {st.median(r['blobs'] for r in runs):.0f} mean {st.mean(r['blobs'] for r in runs):.1f}, MB p50 {st.median(r['MB'] for r in runs):.1f}")
    print("   mean/p50 s:",", ".join(f"{k} {st.mean(r.get(k,0) for r in runs)/1000:.2f}/{st.median(r.get(k,0) for r in runs)/1000:.2f}" for k in KEYS))
print("last row",time.strftime("%d. %H:%M:%S",time.localtime(rows[-1]["atMs"]/1000)),"kinds since 10:58",dict(collections.Counter(r["kind"] for r in rows if r["atMs"]>at("10:58"))))
for name,(start,end) in WINDOWS.items():
    runs=[parse(r) for r in rows if r["kind"]=="offload-run" and start<=r["atMs"]<end];show(name,runs)
    for low,high in((0,5),(5,15),(15,60),(60,10**9)):
        part=[r for r in runs if low<=r["blobs"]<high]
        if part: print(f"      blobs {low}-{high}: n {len(part)}, upload p50 {st.median(r.get('upload',0) for r in part)/1000:.2f} s, away p50 {st.median(r.get('away from it',0) for r in part)/1000:.2f} s, total p50 {st.median(r['total'] for r in part)/1000:.2f} s")

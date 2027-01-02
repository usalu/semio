#!/usr/bin/env python3
"""🤫️ folder-still.py <stage> [minutes, 30]: for a stage that replaces named texts of running Macs (`replacesOwnNewTexts`, see own-texts.py): has nobody written at these files or in their folders there for so long (coordinating session, 1 January 2027, 10:58)? Asks each Mac named for the time of the file and of every file that live has in the same folder or below it, and reads what it sent from there; the file's own folder decides (coordinating session, 11:06). For a folder live does not have yet the next one above that live has is looked at too and told, but decides nothing. Exit 0: still; 1: somebody is at work, or a Mac gave no answer. IT CANNOT SEE a file in that folder that neither live nor a journal knows.
@see own-texts.py"""
import glob,json,os,subprocess,sys,time
S=os.path.expanduser("~/.local/share/semio/");L=os.path.expanduser("~/Documents/semio/");R="/Users/Shared/semio-store/v1/origins/"
def loud(rows,sent,now,minutes):
    """🔊️ rows: path to the time it was last written in ms, None when it is not there; sent: the same from the journal. What is younger than so many minutes, youngest first."""
    last={p:max(v or 0,sent.get(p,0)) for p,v in {**dict.fromkeys(sent),**rows}.items()};return sorted(((v,p) for p,v in last.items() if now*1000-v<60000*minutes),reverse=True)
def below(folder,most=400):
    """📁️ The files live has in a folder and below it; of the checkout's root only those that lie in it directly."""
    if not folder:return [x for x in sorted(os.listdir(L)) if os.path.isfile(L+x) and not x.startswith("._")]
    out=[]
    for a,_,f in os.walk(L+folder):
        out+=[os.path.relpath(os.path.join(a,x),L) for x in f if not x.startswith("._")]
        if len(out)>most:break
    return out[:most]
def known(folder,there=lambda d:os.path.isdir(L+d)):
    """🪜️ The folder itself, or the next one above it that live has."""
    while folder and not there(folder):folder=os.path.dirname(folder)
    return folder
def within(path,folders):return any(path.startswith(d+"/") if d else "/" not in path for d in folders)
def times(mac,paths):
    got={}
    for i in range(0,len(paths),40):
        r=subprocess.run(["repo","fleet","mesh","call",mac,"read","--input=-","--json","--language=en"],input=json.dumps({"paths":paths[i:i+40]},ensure_ascii=False).encode(),capture_output=True,timeout=90,cwd=L).stdout.decode();k=r.find("{")
        if k<0:return None
        for x in json.JSONDecoder().raw_decode(r[k:])[0].get("result",{}).get("rows",[]):got.update({x["path"]:x.get("mtimeMs")} if "sha256" in x or x.get("error")=="missing" else {})
    return got if len(got)==len(set(paths)) else None
def journal(mac,folders,since):
    out={}
    for f in glob.glob(f"{R}{mac}/segments/*.jsonl"):
        if "/._" in f or os.path.getmtime(f)*1000<since:continue
        for l in open(f,encoding="utf8",errors="replace"):
            try:e=json.loads(l)
            except ValueError:continue
            p=e.get("path","");t=int(str(e.get("hlc","0")).split("-")[0])
            if t>=since and within(p,folders):out[p]=max(t,out.get(p,0))
    return out
def main(stage,minutes=30):
    minutes=int(minutes);rows=(json.load(open(S+stage+"/stage.json",encoding="utf8")).get("replacesOwnNewTexts") or {}).get("texts") or [];now=time.time();bad=not rows
    if not rows:print("the stage names no text that is replaced")
    for mac in sorted({r["machine"] for r in rows}):
        own=[r["path"] for r in rows if r["machine"]==mac];folders=sorted({known(os.path.dirname(p)) for p in own});got=times(mac,sorted(set(own)|{q for d in folders for q in below(d)}))
        if got is None:print(mac,"NO WHOLE ANSWER");bad=True;continue
        mine={os.path.dirname(p) for p in own};every=loud(got,journal(mac,sorted(mine|set(folders)),now*1000-60000*minutes),now,minutes);hot=[x for x in every if within(x[1],mine)];bad|=bool(hot);newest=max((v for v in got.values() if v),default=0)
        print(mac,f"{len(got)} files in {len(folders)} folders |","STILL, last written "+time.strftime("%d %b %T",time.localtime(newest/1000)) if not hot else "AT WORK")
        if len(every)>len(hot):print(f"    around it, decides nothing: {len(every)-len(hot)} files, last {time.strftime('%T',time.localtime(max(x[0] for x in every if x not in hot)/1000))}")
        for v,p in hot[:6]:print("   ",time.strftime("%T",time.localtime(v/1000)),p[-110:])
    return 1 if bad else 0
def test():
    n=10_000;assert loud({"a":n*1000-1,"b":None,"c":1},{},n,30)==[(n*1000-1,"a")] and loud({"c":1},{"c":n*1000-5,"d":n*1000-9},n,30)==[(n*1000-5,"c"),(n*1000-9,"d")] and loud({"c":n*1000-1_800_000},{},n,30)==[];assert known("a/b/c",lambda d:d=="a") =="a" and known("a/b",lambda d:True)=="a/b" and known("a",lambda d:False)=="";assert within("a/b/c",{"a/b"}) and not within("a/bc",{"a/b"}) and within("x",{""}) and not within("a/x",{""});print("all good")
if __name__=="__main__":sys.exit(test() if sys.argv[1:]==["test"] else main(*sys.argv[1:]) if len(sys.argv) in(2,3) else __doc__)

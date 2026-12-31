"""🩹️ Puts live back after g1-m08 has sent old texts over newer ones. For every entry of m08's journal since <start>: the version that stood before it (newest entry of any machine older than m08's, else the saved live text of m08-would-replace.json) goes back, but only when
 1. m08's text is not newer work on that version: its base is not that version, or the text is one of the saved unsent texts of m08;
 2. m08's entry is still the newest for the path, and live holds exactly m08's text. A later edit of anybody is never touched;
 3. the text to put back is in the store, or in m08-way-back-texts/, with its checksum.
Deletions by m08 are put back in the same way. New files of m08 are only listed. Writes stages m08-repair-<n>-stage of at most 2,400 files, tools, manifests and locks first. Without --write it only counts. Lands nothing.
Usage: python3 -I m08-repair.py <start: ms, or HH:MM of today> [--write] [--store=<v1 folder> --live=<folder> --out=<folder> --origin=g1-m08 --saved=<json> --side=<folder>: for the test]"""
import collections,glob,hashlib,json,os,re,shutil,sys,time
opt={a[2:].split("=",1)[0]:a.split("=",1)[1] for a in sys.argv if a.startswith("--") and "=" in a};L=opt.get("out",os.path.expanduser("~/.local/share/semio/"));R=opt.get("live","/Users/ueli/Documents/semio/");S=opt.get("store","/Users/Shared/semio-store/v1/");O=opt.get("origin","g1-m08")
a=sys.argv[1];start=int(a) if ":" not in a else int(time.mktime(time.strptime(time.strftime("%Y-%m-%d ")+a,"%Y-%m-%d %H:%M"))*1000)
saved={r["path"]:r for r in json.load(open(opt.get("saved",L+"m08-would-replace.json")))["rows"]};sha=lambda f:hashlib.sha256(open(f,"rb").read()).hexdigest() if os.path.isfile(f) else None;side=opt.get("side",L+"m08-way-back-texts/");blob=lambda s:f"{S}blobs/{s[:2]}/{s}" if os.path.isfile(f"{S}blobs/{s[:2]}/{s}") else side+s
mine={}
for f in sorted(glob.glob(S+f"origins/{O}/segments/*.jsonl")):
    if "/._" in f:continue
    for l in open(f,encoding="utf8",errors="replace"):
        try:e=json.loads(l)
        except ValueError:continue
        if int(e["hlc"][:13])>=start and not e["path"].startswith(".git/"):mine.setdefault(e["path"],[]).append(e)
before={};after=set()
for f in glob.glob(S+"origins/*/segments/*.jsonl"):
    if "/._" in f:continue
    o=f.split("/")[-3]
    for l in open(f,encoding="utf8",errors="replace"):
        i=l.find('"path":"');p=l[i+8:l.find('"',i+8)]
        if p not in mine:continue
        try:e=json.loads(l)
        except ValueError:continue
        if e["hlc"]<mine[p][0]["hlc"]:
            if p not in before or e["hlc"]>before[p]["hlc"]:before[p]=e
        elif o!=O and e["hlc"]>mine[p][-1]["hlc"]:after.add(p)
back=[];why=collections.Counter();listed=[]
for p,E in mine.items():
    last=E[-1];old=before.get(p);target=old.get("sha256") if old and old["operation"]=="put" else None
    if target is None and p in saved and not (old and old["operation"]=="delete"):target=saved[p]["live"]
    now=sha(R+p);theirs=last.get("sha256") if last["operation"]=="put" else None
    if target is None:why["new file of m08, stays"]+=1;listed.append(p);continue
    if theirs==target:why["same text"]+=1;continue
    if p in after:why["somebody wrote later, stays"]+=1;continue
    if theirs is not None and E[0].get("base")==target and not (p in saved and saved[p]["m08"]==theirs):why["m08's own next edit, stays"]+=1;continue
    if now==target:why["live still has the right text"]+=1
    elif now!=theirs:why["live has a third text, LOOK"]+=1;listed.append(p);continue
    if not os.path.isfile(blob(target)) or sha(blob(target))!=target:why["text missing in the store, LOOK"]+=1;listed.append(p);continue
    back.append((p,target,now))
first=lambda p:0 if re.search(r"🦑️repo/🔨️modules/|🔨️modules/🏃️process/",p) or re.search(r"(^|/)(Cargo\.toml|Cargo\.lock|package\.json|(📋️)?project\.json|[^/]*\.lock|tsconfig[^/]*\.json)$",p) else 1
back.sort(key=lambda x:(first(x[0]),x[0]));print(time.strftime("%T"),O,"entries",sum(map(len,mine.values())),"paths",len(mine),"| to put back",len(back),"of them tools and manifests",sum(first(x[0])==0 for x in back),"|",dict(why))
ready=[x for x in back if x[2]!=x[1]];print("   live has its text now and can be put back at once:",len(ready),"| not arrived on live yet, run again:",len(back)-len(ready))
if listed:json.dump(listed,open(L+O[3:]+"-repair-look.json","w"),ensure_ascii=False)
if "--write" in sys.argv:
    n=1
    for i in range(0,len(ready),2400):
        while os.path.exists(f"{L}{O[3:]}-repair-{n}-stage"):n+=1
        D=f"{L}{O[3:]}-repair-{n}-stage/";bases={}
        for p,t,now in ready[i:i+2400]:q=D+"tree/"+p;os.makedirs(os.path.dirname(q),exist_ok=True);shutil.copyfile(blob(t),q);bases[p]=now
        json.dump({"version":1,"id":f"{O[3:]}-repair-{n}","lane":"agent","title":"Live's texts back over the old ones "+O+" sent","after":[],"bases":bases,"deletes":[]},open(D+"stage.json","w"),ensure_ascii=False,indent=1);print("   STAGE",f"{O[3:]}-repair-{n}-stage",len(bases))

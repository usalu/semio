"""🙈️ How many children the gate of a machine does not name (`hidden`, because the sync does not share them), in every source folder its full listing knows. One listing question per 2,000 folders, with a pause; counts only, never a name: the gate gives none. Goes on where it stopped and waits while the machine's attest stands for more than three minutes or its memory guard is not calm. Writes ~/.local/share/semio/<m>-hidden.json.
Usage: python3 -u -B -I hidden-counts.py <m03> [pause s=3]"""
import collections,json,os,sys,time
m=sys.argv[1];pause=float(sys.argv[2]) if len(sys.argv)>2 else 3;L=os.path.expanduser("~/.local/share/semio/");ns={};exec(open(L+"mesh_ask.py").read(),ns);D={""}
for p in json.load(open(L+m+"-full.json"))["files"]:
    if "🎫️tickets" in p:continue
    q=os.path.dirname(p)
    while q and q not in D:D.add(q);q=os.path.dirname(q)
F=L+m+"-hidden.json";O=f"/Users/Shared/semio-store/v1/origins/g1-{m}/";K=json.load(open(F)) if os.path.isfile(F) else {"next":0,"hidden":{}};D=sorted(D);H=K["hidden"];say=lambda *a:print(time.strftime("%T"),m,*a,flush=True);say("folders",len(D))
for i in range(K["next"],len(D),2000):
    while time.time()-os.path.getmtime(O+"attest.json")>180 or json.load(open(O+"memory.json"))["level"]!="calm":time.sleep(60)
    rows,left=ns["ask"](m,"listing",D[i:i+2000],size=2000,partly=True)
    for r in rows:
        if r.get("hidden"):H[r["dir"]]=r["hidden"]
    if i//2000%5==0:say("asked",i+len(rows),"folders with hidden",len(H),"hidden",sum(H.values()))
    json.dump({"next":i+2000,"hidden":H},open(F,"w"),ensure_ascii=False);time.sleep(pause)
say("END folders with hidden",len(H),"hidden children",sum(H.values()));print(collections.Counter(os.path.basename(k) for k in H).most_common(25))

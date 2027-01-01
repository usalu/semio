"""🕰️ Rings when live's hub list is no longer the one it is at the start: says which Mac sent it and when, whether the four old eurocode entries are in it and what else differs, when the list was written on that Mac, and every manifest below 🌎️hub and every entry of that Mac in the ten minutes before. Reads only. Usage, from the checkout root: python3 -I hub-list-bell.py [hours, 11]"""
import glob,hashlib,json,os,subprocess,sys,time
L="🌎️hub/Cargo.toml";rd=lambda:open(L,encoding="utf8").read();a=rd();end=time.time()+3600*float(sys.argv[1] if len(sys.argv)>1 else 11);print(time.strftime("%T"),"watching",hashlib.sha256(a.encode()).hexdigest()[:8],flush=True)
while time.time()<end and rd()==a:time.sleep(20)
b=rd();h=hashlib.sha256(b.encode()).hexdigest();now=time.time()
if b==a:sys.exit("nothing in that time")
A,N=set(a.split("\n")),set(b.split("\n"));R=[]
for f in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
    if now-os.path.getmtime(f)>3600:continue
    for l in open(f,encoding="utf8",errors="replace"):
        try:r=json.loads(l)
        except ValueError:continue
        t=int(r["hlc"].split("-")[0])/1000
        if now-t<1500:R.append((t,f.split("/")[-3],r["operation"],(r.get("sha256") or "")[:8],r["path"]))
R.sort();W=[r for r in R if r[4]==L and r[3]==h[:8]];c=lambda t:time.strftime("%T",time.localtime(t));print(time.strftime("%T"),"LIVE'S LIST IS NOW",h[:8],"| came:",*(x[:90] for x in N-A),"| went:",*(x[:90] for x in A-N),sep="\n  ")
if W:
    t,m=W[-1][0],W[-1][1];print("sent by",m,c(t))
    try:e=next(x for x in json.loads(subprocess.run(["repo","fleet","mesh","call",m,"listing","--json","--language=en","--input="+json.dumps({"dirs":["🌎️hub"]},ensure_ascii=False)],capture_output=True,text=True,timeout=40).stdout)["result"]["rows"][0]["entries"] if x[0]=="Cargo.toml");print("written there",c(e[3]/1000),"size",e[2])
    except Exception as x:print("time on the Mac not known",type(x).__name__)
    print("in the ten minutes before:",*(" ".join((c(r[0]),*r[1:4],r[4][-110:])) for r in R if t-600<r[0]<=t and (r[1]==m or r[4].startswith("🌎️hub") and r[4].endswith("Cargo.toml"))),sep="\n  ")

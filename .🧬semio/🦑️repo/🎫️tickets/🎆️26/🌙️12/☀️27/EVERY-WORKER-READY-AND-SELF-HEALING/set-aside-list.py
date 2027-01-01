"""📜️ Lists, one Mac after the other, every text its sync has set aside since <since> (mesh verb `lost`, op `list`, pages of 100) and names the journals that carried its sum. Reads only. Writes <out.json> after each Mac, in the form set-aside-secure.py and set-aside-judge.py take (`landings` stays empty). Usage: set-aside-list.py <since dd.mm.yyyy> <out.json> <g1-m20>…"""
import collections,glob,json,os,subprocess,sys,time
os.nice(max(0,15-os.nice(0)));os.environ["SEMIO_LANGUAGE"]="en";R="/Users/ueli/Documents/semio";since=time.mktime(time.strptime(sys.argv[1],"%d.%m.%Y" if len(sys.argv[1])==10 else "%d.%m.%Y %H:%M"))*1000;out=sys.argv[2];O="/Users/Shared/semio-store/v1/";all=[];state={}
def call(m,inp):
    why="no answer"
    for n in range(4):
        try:
            q=subprocess.run(["repo","fleet","mesh","call",m,"lost","--json","--input="+json.dumps(inp)],cwd=R,capture_output=True,timeout=120).stdout.decode();d=json.JSONDecoder().raw_decode(q[q.find('{"ok"'):])[0]
            if d["ok"]:return d["result"],None
            why=str(d.get("error"))[:120]
            if any(w in json.dumps(d) for w in("denied","is down","not in the roster")):break
        except Exception as e:why=repr(e)[:120]
        time.sleep(4)
    return None,why
for m in sys.argv[3:]:
    rows={};after=None;why=None
    while True:
        r,why=call(m,{"op":"list","sinceMs":since,"limit":100,**({"after":after} if after else {})})
        if r is None:break
        rows.update({x.get("round"):x for x in r["rows"]});n=r.get("next")
        if not n or n==after:break
        after=n;time.sleep(.3)
    state[m]=why or "whole";bad=[x for x in rows.values() if "sha256" not in x];good=[x for x in rows.values() if "sha256" in x];S={x["sha256"] for x in good};J=collections.defaultdict(set)
    if S:
        for f in glob.glob(O+"origins/*/segments/*.jsonl"):
            if "/._" in f:continue
            for l in open(f,errors="replace"):
                i=l.find('"sha256":"')
                if i>0 and l[i+10:i+74] in S:J[l[i+10:i+74]].add(f.split("/")[-3])
    for x in good:x.update(mac=m,journal=sorted(J.get(x["sha256"],[])),blob=os.path.exists(O+"blobs/"+x["sha256"][:2]+"/"+x["sha256"]),landings=[]);all.append(x)
    u=[x for x in good if not x["journal"]];print(time.strftime("%T"),m,state[m],"| set aside",len(rows),"unreadable rounds",len(bad),"| no journal",len(u),"different sums",len({x["sha256"] for x in u}),"paths",len({x["path"] for x in u}),"MiB",round(sum({x["sha256"]:x["bytes"] for x in u}.values())/2**20,1),"above 1 MiB",sum(x["bytes"]>2**20 for x in u),"| days",dict(sorted(collections.Counter(time.strftime("%d.",time.localtime(x["writtenMs"]/1000)) for x in u).items())),flush=True)
    json.dump(all,open(out+".new","w"),ensure_ascii=False);os.replace(out+".new",out);json.dump(state,open(out+".state","w"))
print("END",state)

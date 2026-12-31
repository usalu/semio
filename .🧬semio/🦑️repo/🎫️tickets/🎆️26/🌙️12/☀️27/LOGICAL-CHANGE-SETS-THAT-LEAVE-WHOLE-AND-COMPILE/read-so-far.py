"""👓️ How far some machines have read the hub's journal: finds where the files of a stage stand in the segments of g1-server and compares with the cursor each machine publishes (`attest.json`, cursors). Reads the hub's own disk only. Usage: python3 -I read-so-far.py <stage> <g1-m18> ..."""
import glob,json,os,sys,time
H=os.path.expanduser("~/.local/share/semio/");O="/Users/Shared/semio-store/v1/origins/";b={p.encode() for p in json.load(open(H+sys.argv[1]+"/stage.json"))["bases"]};at=None
for f in sorted(glob.glob(O+"g1-server/segments/*.jsonl"))[-3:]:
    n=0;g=int("".join(c for c in os.path.basename(f) if c.isdigit()))
    for l in open(f,"rb"):
        n+=len(l);i=l.find(b'"path":"')
        if i>=0 and l[i+8:l.find(b'"',i+8)] in b:at=(g,n,int(json.loads(l)["hlc"].split("-")[0])/1000)
last=sorted(glob.glob(O+"g1-server/segments/*.jsonl"))[-1];end=(int("".join(c for c in os.path.basename(last) if c.isdigit())),os.path.getsize(last))
print(time.strftime("%T"),"the stage's last event: segment",at[0],"byte",at[1],"sent",time.strftime("%T",time.localtime(at[2])),"| end of the journal",end)
for m in sys.argv[2:]:
    a=json.load(open(O+m+"/attest.json"));c=(a.get("cursors") or {}).get("g1-server") or {};s,y=c.get("segment",0),c.get("bytes",0);q=a.get("queue") or {}
    print(m,"has read to",s,y,"->","READ" if (s,y)>=at[:2] else f"not yet, {at[1]-y if s==at[0] else '?'} bytes before it","| waiting to be applied",len(q.get("incoming") or []) if isinstance(q.get("incoming"),list) else q.get("incoming"))

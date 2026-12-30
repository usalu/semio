"""⏱️ For late halves of one machine: when the importer was sent, when the new file was last written there and when it was sent (by whom), so that the wait of the file itself is known. Asks the machine once, only for these paths. Usage: python3 -I late-new-files.py <g1-m21> <half-sets.tsv> [cases=20]"""
import base64,glob,hashlib,json,os,re,statistics,sys,time
HERE=os.path.dirname(os.path.abspath(__file__));source=open(HERE+"/missing-now.py",encoding="utf8").read().rsplit("\nmain()",1)[0];base={"__name__":"m","__file__":HERE+"/missing-now.py"};exec(compile(source,"missing-now.py","exec"),base)
machine,n=sys.argv[1],int(sys.argv[3]) if len(sys.argv)>3 else 20
rows=[l.rstrip("\n").split("\t") for l in open(sys.argv[2],encoding="utf8")];cases={}
for at,origin,seconds,how,by,path,missing in rows:
    if origin==machine and int(seconds)>60 and how=="arrived":
        for m in missing.split(" "):cases.setdefault(m,(at,by,path))
first={}
for f in glob.glob(base["half"]["STORE"]+"origins/*/segments/*.jsonl"):
    if "/._" in f:continue
    for l in open(f,encoding="utf8",errors="replace"):
        i=l.find('"path":"');p=l[i+8:l.find('"',i+8)]
        if p in cases:
            e=json.loads(l)
            if e["operation"]=="put" and(p not in first or e["hlc"]<first[p][0]):first[p]=(e["hlc"],f.split("/")[-3],e["sha256"])
step=max(1,len(cases)//n);chosen=sorted(cases,key=lambda p:cases[p][0])[::step][:n]
_,have,error=base["ask"](machine,chosen);print(machine,"cases",len(cases),"chosen",len(chosen),"answer",error or "complete")
waits=[]
for p in chosen:
    at,by,importer=cases[p];sent=int(first[p][0][:13])/1000 if p in first else None;row=have.get(p,{});edit=time.mktime(time.strptime("2026-12-"+at,"%Y-%m-%d %H:%M:%S"));same=bool(sent) and row.get("sha256")==first[p][2]
    wrote=row.get("mtimeMs",0)/1000 if same else None;wait=sent-wrote if sent and wrote else None
    if wait is not None and first[p][1]==machine:waits.append(wait)
    print("edit",at,"| file written",time.strftime("%d %H:%M:%S",time.localtime(wrote)) if wrote else "not known","| file sent",time.strftime("%d %H:%M:%S",time.localtime(sent)) if sent else "-","by",first.get(p,("","-"))[1],"| after the edit",round(sent-edit) if sent else "-","s | file waited",round(wait) if wait is not None else "-","s |",p[-70:])
if waits:print("own files: middle wait",round(statistics.median(waits)),"s, longest",round(max(waits)),"s, of",len(waits))

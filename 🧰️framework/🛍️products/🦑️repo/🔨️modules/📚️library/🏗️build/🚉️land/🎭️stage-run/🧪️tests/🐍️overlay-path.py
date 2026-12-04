import hashlib,json,os,re,sys

def name(stage,lane):
    label=re.sub(r"^[^A-Za-z0-9]+","",re.sub(r"[^A-Za-z0-9._-]+","-",lane))[:16] or "stage"
    return "st-"+label+"-"+hashlib.sha256(stage.encode("utf-8")).hexdigest()[:6]

def real_folders(overlay,names):
    return [n for n in names if os.path.islink(os.path.join(overlay,n))]

if __name__=="__main__":
    if sys.argv[1]=="paths":
        rows=json.load(open(sys.argv[2],encoding="utf-8"))["cases"]
        print(json.dumps([{**r,"name":name(r["stage"],r["lane"]),"path":r["base"]+"/"+name(r["stage"],r["lane"])} for r in rows],ensure_ascii=False))
    else:
        print(json.dumps(real_folders(sys.argv[2],sys.argv[3:]),ensure_ascii=False))

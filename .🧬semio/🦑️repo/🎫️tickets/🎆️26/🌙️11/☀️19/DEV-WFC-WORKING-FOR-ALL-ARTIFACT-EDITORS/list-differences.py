import json,os,subprocess,sys,time
o,roots=sys.argv[1],sys.argv[2:]
dirs=list(roots)
while dirs:
    b,dirs=dirs[:200],dirs[200:]
    r=subprocess.run(["repo","fleet","mesh","call",o,"listing","--input=-","--json"],input=json.dumps({"dirs":b}),capture_output=True,text=True,timeout=90)
    a=json.loads(r.stdout.strip().splitlines()[0])["result"]
    for row in a["rows"]:
        for n,k,size,m in row.get("entries",[]) or []:
            p=f"{row['dir']}/{n}"
            if k=="d":
                if n not in('node_modules','🤖️generated','.cache','target'): dirs.append(p)
            else:
                here=os.stat(p) if os.path.exists(p) else None
                if not here or here.st_size!=size: print('absent' if not here else 'older here' if here.st_mtime<m/1000 else 'newer here',time.strftime('%d.%m %H:%M',time.localtime(m/1000)),time.strftime('%d.%m %H:%M',time.localtime(here.st_mtime)) if here else '-',size,here.st_size if here else 0,p,flush=True)
    dirs+=a.get("rest",[])

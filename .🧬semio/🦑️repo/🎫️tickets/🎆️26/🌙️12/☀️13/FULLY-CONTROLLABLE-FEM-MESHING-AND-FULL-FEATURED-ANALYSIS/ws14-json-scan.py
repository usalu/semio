import json,os,sys
root=sys.argv[1]
for d,_,fs in os.walk(root):
    if "target" in d.split(os.sep) or "node_modules" in d: continue
    for f in fs:
        if not f.endswith(".json"): continue
        p=os.path.join(d,f)
        s=open(p,encoding="utf8",newline="").read()
        if '"spring' not in s: continue
        try: o=json.loads(s)
        except Exception as e: print("BAD",p); continue
        same=json.dumps(o,indent=2,ensure_ascii=False)==s.rstrip("\n").replace("\r\n","\n") or json.dumps(o,indent=2,ensure_ascii=False)+"\n"==s
        hits=[]
        def walk(x,path):
            if isinstance(x,dict):
                if "spring" in x or "springTx" in x or "springTz" in x:
                    hits.append(path)
                for k,v in x.items(): walk(v,path+"/"+k)
            elif isinstance(x,list):
                for i,v in enumerate(x): walk(v,path+f"[{i}]")
        walk(o,"")
        print(same, p.replace(root,"")[-90:], [h[-60:] for h in hits])

import json,subprocess,sys,time,os
vectors,binary,out=sys.argv[1:4]
env=dict(os.environ,SEMIO_LANGUAGE="en")
rows=[]
for case in json.load(open(vectors,encoding="utf8"))["cases"]:
    start=time.time()
    run=subprocess.run([binary,"run",case["task"],"--dry-run","--graph-policy=current","--tool=semio"],capture_output=True,text=True,env=env,timeout=240)
    elapsed=int((time.time()-start)*1000)
    rows.append({"task":case["task"],"exit":run.returncode,"equal":run.stdout.strip()==case["expected"].strip(),"milliseconds":elapsed,"bytes":len(run.stdout),"tsMilliseconds":case["milliseconds"],"stderrHead":run.stderr.strip().splitlines()[-1][:160] if run.stderr.strip() else ""})
    print(json.dumps(rows[-1],ensure_ascii=False),flush=True)
json.dump(rows,open(out,"w",encoding="utf8"),indent=1,ensure_ascii=False)

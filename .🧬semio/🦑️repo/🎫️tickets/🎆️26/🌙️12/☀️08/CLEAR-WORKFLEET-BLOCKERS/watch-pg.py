import json,os,time,glob
root="/Users/ueli/Documents/semio/.cache/f"
out=os.path.join(os.path.dirname(os.path.abspath(__file__)),"🗑️generated","pg","watch.jsonl")
seen={}
for tick in range(31):
    row={"tick":tick,"at":time.strftime("%H:%M:%S")}
    try:
        h=json.load(open(root+"/health.json"));row["code"]=h["code"][:12];row["wallAge"]=round(time.time()-h["wallMs"]/1000)
        row["findings"]=sorted({(f["kind"],f["reason"],f["sample"][0]) for f in h.get("findings",[])})
    except Exception as e: row["health"]=str(e)
    held=forced=0
    for p in glob.glob(root+"/host-log/*.log"):
        try:
            t=open(p,encoding="utf8",errors="ignore").read()
            held+=t.count('"module-held"');forced+=t.count('"module-forced"')
        except Exception: pass
    row["hostLogHeld"]=held;row["hostLogForced"]=forced
    open(out,"a",encoding="utf8").write(json.dumps(row,ensure_ascii=False)+"\n")
    time.sleep(60)

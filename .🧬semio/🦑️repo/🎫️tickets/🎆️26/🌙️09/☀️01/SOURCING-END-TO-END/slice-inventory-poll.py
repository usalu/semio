import json,time,sys
out=open(sys.argv[1],"a")
last=None
end=time.time()+3600
while time.time()<end:
    try:
        d=json.load(open('/Users/ueli/Documents/semio/.cache/f/slice-memory.json'))
        row={"t":time.strftime("%H:%M:%S"),"pid":d["pid"],"up":d["uptimeSeconds"],"phase":d["phase"]["name"][:90],"done":d["phase"]["done"],"total":d["phase"]["total"],"inv":d["sources"].get("inventory")}
        key=json.dumps([row["pid"],row["phase"],row["done"]//50,json.dumps(row["inv"])[:300]])
        if key!=last:
            out.write(json.dumps(row,ensure_ascii=False)+"\n");out.flush();last=key
    except Exception as e:
        pass
    time.sleep(4)

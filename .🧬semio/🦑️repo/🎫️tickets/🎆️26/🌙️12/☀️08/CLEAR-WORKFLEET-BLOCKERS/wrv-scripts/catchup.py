"""WRV: samples queue.incoming, files, sync, wall of origins every 60 s (python3 -I catchup.py out.json minutes m20 m06 ...)"""
import json,sys,time
out=sys.argv[1];minutes=int(sys.argv[2]);origins=sys.argv[3:];rows=[]
for i in range(minutes):
    for o in origins:
        try:
            a=json.load(open(f"/Users/Shared/semio-store/v1/origins/g1-{o}/attest.json"))
            rows.append({"t":int(time.time()),"o":o,"incoming":a.get("queue",{}).get("incoming"),"files":a.get("files"),"sync":a.get("sync"),"wall":a.get("wallMs"),"digest":a.get("daemonDigest","")[:12]})
        except Exception as e: rows.append({"t":int(time.time()),"o":o,"error":str(e)})
    json.dump(rows,open(out,"w"))
    time.sleep(60)

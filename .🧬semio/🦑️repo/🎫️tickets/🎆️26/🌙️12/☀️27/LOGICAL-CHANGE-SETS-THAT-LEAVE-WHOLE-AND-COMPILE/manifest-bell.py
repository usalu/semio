"""🔔️ Ends as soon as half-watch-2.py names a Cargo.toml whose members or path crates the fleet lacks, printing the row; rows older than its start are not counted. Usage: python3 -I manifest-bell.py <seconds>"""
import json,os,sys,time
f=os.path.dirname(os.path.abspath(__file__))+"/half-watch.jsonl";at=os.path.getsize(f);end=time.time()+float(sys.argv[1])
while time.time()<end:
    with open(f,"rb") as h:h.seek(at);data=h.read()
    cut=data.rfind(b"\n")+1;at+=cut
    for line in data[:cut].decode("utf8").split("\n"):
        if line and (row:=json.loads(line))["state"]=="half" and row["path"].endswith("Cargo.toml"):print(line);raise SystemExit
    time.sleep(10)
print("quiet")

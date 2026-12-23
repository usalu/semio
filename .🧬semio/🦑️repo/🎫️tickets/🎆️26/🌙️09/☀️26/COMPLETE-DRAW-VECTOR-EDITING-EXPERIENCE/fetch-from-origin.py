"""📥️ Creates the named files from one peer through the read-only mesh verb; verifies sha256 and never overwrites."""
import json,subprocess,os,base64,hashlib,sys
origin,paths=sys.argv[1],[p for p in sys.argv[2:] if not os.path.lexists(p)]
env=dict(os.environ,SEMIO_LANGUAGE="en")
p=subprocess.run(["repo","fleet","mesh","call",origin,"read","--input="+json.dumps({"paths":paths},ensure_ascii=False),"--json"],capture_output=True,text=True,env=env)
for row in json.JSONDecoder().raw_decode(p.stdout[p.stdout.index("{"):])[0]["result"]["rows"]:
    if "base64" not in row: print("refused",row.get("error"),row["path"]); continue
    data=base64.b64decode(row["base64"]); assert hashlib.sha256(data).hexdigest()==row["sha256"]
    if os.path.lexists(row["path"]): continue
    os.makedirs(os.path.dirname(row["path"]),exist_ok=True)
    with open(row["path"],"xb") as f: f.write(data)
    print("created",len(data),row["path"])

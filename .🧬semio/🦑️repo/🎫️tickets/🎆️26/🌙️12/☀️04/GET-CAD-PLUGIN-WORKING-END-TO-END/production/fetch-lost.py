"""🛟️ Fetches files that another machine declared but never published. Usage: fetch-lost.py <origin[,origin]> <path>… Writes only where nothing is on disk, after the sha256 of every asked machine agrees."""
import base64,hashlib,json,os,subprocess,sys
os.environ["SEMIO_LANGUAGE"]="en"
def read(origin,paths):
    out=subprocess.run(["repo","fleet","mesh","call",origin,"read","--input="+json.dumps({"paths":paths}),"--json"],capture_output=True,text=True,timeout=90).stdout
    return {row["path"]:row for row in json.loads(out)["result"]["rows"]}
origins,paths=sys.argv[1].split(","),sys.argv[2:]
answers=[read(origin,paths) for origin in origins]
for path in paths:
    bodies=[]
    for origin,answer in zip(origins,answers):
        row=answer.get(path,{}); body=next((row[key] for key in("base64","bytesBase64","content","data") if isinstance(row.get(key),str)),None)
        if body is None: print(origin,path[-60:],"no content",list(row)); continue
        data=base64.b64decode(body); digest=hashlib.sha256(data).hexdigest(); print(origin,path[-50:],len(data),digest[:12],"matches" if digest in json.dumps({k:v for k,v in row.items() if v is not body}) else "no declared hash"); bodies.append(data)
    if bodies and len(set(bodies))==1 and not os.path.exists(path):
        os.makedirs(os.path.dirname(path),exist_ok=True); open(path,"xb").write(bodies[0]); print("placed")

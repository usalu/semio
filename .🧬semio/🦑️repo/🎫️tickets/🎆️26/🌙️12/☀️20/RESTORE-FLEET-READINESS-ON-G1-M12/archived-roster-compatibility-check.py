"""🧪 Check the archived policy against the local guarded deadline contract."""
import base64,hashlib,json,subprocess
sha="1e892990805e5a320434fdb880ab5fc28262d167"
r=subprocess.run(["repo","tools","exec","--light","gh","--","api",f"repos/usalu/semio/git/blobs/{sha}","--jq","{sha,size,encoding,content}"],capture_output=True,check=True,timeout=12)
v=json.loads(r.stdout);data=base64.b64decode(v["content"],validate=False)
assert v["sha"]==sha and v["size"]==len(data) and hashlib.sha1(f"blob {len(data)}\0".encode()+data).hexdigest()==sha
assert hashlib.sha256(data).hexdigest()=="b65f452e04ecf94c44930de91e36634ba7a3e306b1ad8cf70a1ac1a6513ff000"
doc=json.loads(data);assert "roster" not in doc["policy"]
assert all(k not in doc["errors"] for k in ("policy-roster-missing","policy-roster-invalid"))
script="const Ajv=require('ajv');let s='';process.stdin.on('data',x=>s+=x).on('end',()=>{let d=JSON.parse(s);let f=new Ajv().compile({type:'integer',minimum:1});let v=d.policy?.roster?.deadlineMilliseconds;if(v!==undefined||f(v))process.exit(1);console.log(JSON.stringify({archivedDeadline:'missing',ajvAccepts:false}));});"
result=subprocess.run(["repo","tools","exec","--light","node","--","-e",script],input=data,capture_output=True,check=True,timeout=12)
assert b'"archivedDeadline":"missing"' in result.stdout
print(json.dumps({"archiveBlob":sha,"deadline":"missing","diagnosticMessages":"missing","independentAjv":"rejects","candidateCanQualify":False}))

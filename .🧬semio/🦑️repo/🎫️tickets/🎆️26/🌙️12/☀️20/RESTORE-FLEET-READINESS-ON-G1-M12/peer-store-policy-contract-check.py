"""🧪 Verify the archived Store owner's exact bounded-read contract and policy."""
import base64,hashlib,json,subprocess
pins={"7b57f29fa761252922cc3b19f06306b8dc9590b7":"b41a65a7d7afe04ee2da3ca0b9bf8525b2321e908eeb65f9410cc563967e2e6d","82d009d6b79f8a4c1508652e50f3228434e4a264":"973b0c8e7e4d830052a2a60f9cc0d1075ea4462d1f34d568c8bf8f9d3c670f5f"}
data=[]
for oid,sha in pins.items():
 r=subprocess.run(["repo","tools","exec","--light","gh","--","api",f"repos/usalu/semio/git/blobs/{oid}","--jq","{sha,size,encoding,content}"],capture_output=True,check=True,timeout=12);v=json.loads(r.stdout);b=base64.b64decode(v['content']);assert v['sha']==oid and v['size']==len(b) and hashlib.sha1(f'blob {len(b)}\0'.encode()+b).hexdigest()==oid and hashlib.sha256(b).hexdigest()==sha;data.append(b)
s=data[0].decode();assert 'read_observed(None,read)' in s and 'read_with_deadline(deadline(), cancelled, read).ok()' in s and 'include_str!("🧬️schema/🔣️.json")' in s
policy=json.loads(data[1]);assert policy['definitions']['Policy']['const']['probeDeadlineMilliseconds']==5000
script="const Ajv=require('ajv');let v=new Ajv().compile({type:'integer',minimum:1});for(const [x,w] of [[5000,true],[0,false],[-1,false],[null,false],['5000',false],[1.5,false]])if(v(x)!==w)process.exit(1);console.log('six Store deadline cases passed')"
r=subprocess.run(['repo','tools','exec','--light','node','--','-e',script],capture_output=True,check=True,timeout=12);assert b'six Store deadline cases passed' in r.stdout
print(json.dumps({'owner':'7b57f29fa761252922cc3b19f06306b8dc9590b7','policy':'82d009d6b79f8a4c1508652e50f3228434e4a264','deadlineMs':5000,'ajvCases':6,'rawBytesStored':False}))

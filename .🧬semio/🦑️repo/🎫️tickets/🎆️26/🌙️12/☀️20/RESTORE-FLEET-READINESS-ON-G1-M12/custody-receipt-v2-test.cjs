/** 🔣 Validate versioned receipt shape and digest binding on synthetic bytes. */
const {readFileSync}=require("node:fs"),{join}=require("node:path"),{createHash}=require("node:crypto"),Ajv=require("ajv"),assert=require("node:assert/strict");
const schema=JSON.parse(readFileSync(join(__dirname,"custody-receipt-v2.schema.json"),"utf8"));
const validate=new Ajv({strict:true}).compile(schema),digest=value=>createHash("sha256").update(JSON.stringify(value)).digest("hex"),id="a".repeat(64),sha="b".repeat(64);
const intent={version:2,kind:"intent",operationId:id,rootIdentity:"root-1",parentIdentity:"parent-1",path:"notes.txt",peerHlc:"0000000000001-000000-a",peerSha256:sha,peerBytes:4};
const custody={version:2,kind:"custody",operationId:id,intentDigest:digest(intent),retainedIdentity:"inode-1",snapshotSha256:"c".repeat(64),snapshotBytes:4};
const commit={version:2,kind:"committed",operationId:id,intentDigest:digest(intent),custodyDigest:digest(custody),targetIdentity:"inode-2",peerSha256:sha};
const chain=(a,b,c)=>[a,b,c].every(x=>validate(x))&&a.operationId===b.operationId&&a.operationId===c.operationId&&b.intentDigest===digest(a)&&c.intentDigest===digest(a)&&c.custodyDigest===digest(b)&&c.peerSha256===a.peerSha256;
assert(chain(intent,custody,commit));
assert(!validate({...intent,extra:true}));assert(!validate({...custody,snapshotSha256:"C".repeat(64)}));assert(!validate({...commit,version:1}));
assert(!chain(intent,{...custody,intentDigest:"d".repeat(64)},commit));assert(!chain(intent,custody,{...commit,peerSha256:"d".repeat(64)}));
console.log("Ajv receipt v2: valid chain and five invalid shape/binding cases passed");

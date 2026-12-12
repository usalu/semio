import {scriptCompilerAdmissionControlV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🎟️capacity/🟦️.ts";
import {createScriptProcessEnvelope,withScriptProcessEnvelope} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import {mkdtempSync,mkdirSync,readdirSync} from "node:fs";import {join} from "node:path";import {randomBytes} from "node:crypto";import {tmpdir} from "node:os";
const api=await import("/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🔒️leases/🟦️.ts");
await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"lease-debug",maximumElapsedMilliseconds:0},{},Date.now()),async invocation=>{
 const control=scriptCompilerAdmissionControlV1(invocation,"test:resource-leases",0);
 const d=join(mkdtempSync(join(process.argv[2]!,"d-")),"retention");mkdirSync(d);
 const held=await api.acquireQueuedResourceLease({directory:d,resource:"real-retained-claim",mode:"shared",owner:randomBytes(16).toString("base64url"),signal:control.signal,control});
 const cd=join(d,"claims"),keep=join(d,"keep.bin"),file=readdirSync(cd).find(n=>!n.startsWith("d92d"))!;console.log("files",readdirSync(cd),readdirSync(d));require("node:fs").copyFileSync(join(cd,file),keep);
 console.log("first",await api.retireResourceQueueClaimsV1(d,control));held.release();require("node:fs").copyFileSync(keep,join(cd,file));
 console.log("claims",readdirSync(join(d,"claims")));
 const ret=await import("/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🔒️leases/♻️retirement/🟦️.ts");{const c=join(d,"claims");const n=readdirSync(c)[0];console.log("cand",ret.captureResourceLeaseCandidateV1(c,n)?.path,require("node:fs").lstatSync(join(c,n)));}
 await new Promise(r=>setTimeout(r,3000));console.log("settled",await api.retireResourceQueueClaimsV1(d,control));
 console.log("claims",readdirSync(join(d,"claims")));
});

import {strict as assert} from "node:assert";
import {createHash} from "node:crypto";
import {readFile,writeFile} from "node:fs/promises";
import {join,basename} from "node:path";
import {pathToFileURL} from "node:url";
const origin=process.env.SEMIO_SOURCE_ORIGIN!, stage=process.cwd(), output=process.env.SEMIO_CAPTURE_REPORT!;
const module="🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
assert((await readFile(join(origin,module))).equals(await readFile(join(stage,module))));
const api=await import(pathToFileURL(join(stage,module)).href);
const state=join(origin,".cache"),prior=process.env.SEMIO_PREVIOUS_CUT!;
const previous=await api.requireCheckoutSnapshotRootV1(join(state,"s",prior),origin);
await api.holdCheckoutSnapshotV1(origin,prior,state);
const signal=AbortSignal.timeout(600000), started=performance.now();
const cut=await api.captureCheckoutSnapshotV1({workspace:origin,state,omitGeneratedOutputLinks:true,signal,
 onProgress:(v:any)=>console.log(v.text),onEvent:console.log});
const receipt=await api.requireCheckoutSnapshotRootV1(cut.root,origin);
assert.equal(receipt.digest,cut.digest);
const elapsedCapture=(performance.now()-started)/1000;
const observed=await api.verifyCheckoutSnapshotV1(cut.root,{signal,strictLinks:true,onProgress:(count:number)=>{if(count%32768===0)console.log("checked",count);}});
assert.equal(observed.digest,cut.digest);assert(observed.ok);assert.deepEqual(observed.extra,[]);
assert.equal((await api.requireCheckoutSnapshotRootV1(join(state,"s",prior),origin)).digest,previous.digest);
const lock=createHash("sha256").update(await readFile(join(cut.root,"Cargo.lock"))).digest("hex");
const proof={root:cut.root,origin,digest:cut.digest,files:cut.files,links:cut.links,bytes:cut.bytes,attempts:cut.attempts,
 lock,sourceModule:module,previous:basename(prior),elapsedCapture,elapsedVerify:(performance.now()-started)/1000-elapsedCapture};
await writeFile(output,JSON.stringify(proof));console.log(JSON.stringify(proof));

import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {join,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {localGuestFetchV1} from "./📥️fetch.mjs";
import {readBoundedGuestFileV1} from "./🟦️.ts";
const [source,moduleRoot,expectedComponent,expectedBridge,...extra]=process.argv.slice(2);assert.equal(extra.length,0);assert.ok(source&&moduleRoot&&expectedComponent&&expectedBridge);assert.equal(resolve(source),source);assert.equal(resolve(moduleRoot),moduleRoot);
const capacity=await import(pathToFileURL(join(process.cwd(),"🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts")).href),policyDocument=JSON.parse((await readBoundedGuestFileV1(join(process.cwd(),"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json"),2097152)).toString()),policy=capacity.readHostCapacityPolicyV1(policyDocument.hostCapacity),grant=capacity.readLiveHostCapacityReservationV1(process.env,policy);
if(!grant||grant.retainReservation!==true||grant.reservedMegabytes<2048||grant.cpu<1)throw Error("Live retained 2048 MiB guest grant required");const admission={reservedMegabytes:grant.reservedMegabytes,retained:true};console.log(JSON.stringify({version:1,kind:"bim-local-guest-admission",...admission}));
assert.equal(typeof WebAssembly.Suspending,"function");assert.equal(typeof WebAssembly.promising,"function");
const receiptPath=join(moduleRoot,"🧾️receipt.json"),bridgePath=join(moduleRoot,"🌉️bridge.js"),receipt=JSON.parse((await readBoundedGuestFileV1(receiptPath,65536)).toString());assert.equal(receipt.wasmSha256,expectedComponent);assert.equal(createHash("sha256").update(await readBoundedGuestFileV1(bridgePath,1048576)).digest("hex"),expectedBridge);
const fixture=JSON.parse((await readBoundedGuestFileV1(join(source,"🌎️hub/🧩️compositions/🏙️bim/🧪️tests/🧫️fixtures/🛂️committed-descriptor/🔣️.json"),2097152)).toString());
assert.deepEqual(fixture.applicationIds,["s.bim.model@1/*#editor","s.bim.model@1/*#viewer"]);
const completed=new Promise((resolve,reject)=>{globalThis.self={postMessage(value){value.error?reject(Error(value.error)):resolve(value);}};});
globalThis.fetch=localGuestFetchV1(moduleRoot);await import(pathToFileURL(join(source,"🌎️hub/🧩️compositions/🏙️bim/🧪️tests/🌐️guest/👷️worker/🟦️.ts")).href);assert.equal(typeof self.onmessage,"function");
const start=performance.now(),timer=setTimeout(()=>{console.error("guest timed out");process.exit(2);},fixture.browserCaller.lifetimeUs/1000);
try{self.onmessage({data:{...fixture,applicationIds:fixture.applicationIds,moduleUrl:pathToFileURL(bridgePath).href}});const result=await completed;assert.deepEqual(result.applicationIds,fixture.applicationIds);assert.deepEqual(JSON.parse((await readBoundedGuestFileV1(receiptPath,65536)).toString()),receipt);const finalGrant=capacity.readLiveHostCapacityReservationV1(process.env,policy);if(!finalGrant||finalGrant.id!==grant.id||finalGrant.retainReservation!==true||finalGrant.reservedMegabytes<2048||finalGrant.cpu<1)throw Error("Guest grant changed");console.log(JSON.stringify({version:1,kind:"bim-local-guest-result",componentSha256:receipt.wasmSha256,bridgeSha256:expectedBridge,admission,result:{...result,stockReturned:true},elapsedMs:performance.now()-start,maxRssKiB:process.resourceUsage().maxRSS}));}finally{clearTimeout(timer);}

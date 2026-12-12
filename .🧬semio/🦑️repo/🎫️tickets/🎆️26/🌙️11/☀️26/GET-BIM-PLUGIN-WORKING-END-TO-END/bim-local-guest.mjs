import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {createHash} from "node:crypto";
import {join,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {localGuestFetchV1} from "./bim-local-fetch.mjs";
const [source,moduleRoot,expectedComponent,expectedBridge,...extra]=process.argv.slice(2);assert.equal(extra.length,0);assert.ok(source&&moduleRoot&&expectedComponent&&expectedBridge);assert.equal(resolve(source),source);assert.equal(resolve(moduleRoot),moduleRoot);
assert.equal(typeof WebAssembly.Suspending,"function");assert.equal(typeof WebAssembly.promising,"function");
const receiptPath=join(moduleRoot,"🧾️receipt.json"),bridgePath=join(moduleRoot,"🌉️bridge.js"),receipt=JSON.parse(await readFile(receiptPath,"utf8"));assert.equal(receipt.wasmSha256,expectedComponent);assert.equal(createHash("sha256").update(await readFile(bridgePath)).digest("hex"),expectedBridge);
const fixture=JSON.parse(await readFile(join(source,"🌎️hub/🧩️compositions/🏙️bim/🧪️tests/🧫️fixtures/🛂️committed-descriptor/🔣️.json"),"utf8"));
const completed=new Promise((resolve,reject)=>{globalThis.self={postMessage(value){value.error?reject(Error(value.error)):resolve(value);}};});
globalThis.fetch=localGuestFetchV1(moduleRoot);await import(pathToFileURL(join(source,"🌎️hub/🧩️compositions/🏙️bim/🧪️tests/🌐️guest/👷️worker/🟦️.ts")).href);assert.equal(typeof self.onmessage,"function");
const start=performance.now(),timer=setTimeout(()=>{console.error("guest timed out");process.exit(2);},fixture.browserCaller.lifetimeUs/1000);
try{self.onmessage({data:{...fixture,applicationIds:fixture.applicationIds,moduleUrl:pathToFileURL(bridgePath).href}});const result=await completed;assert.deepEqual(result.applicationIds,fixture.applicationIds);assert.deepEqual(JSON.parse(await readFile(receiptPath,"utf8")),receipt);console.log(JSON.stringify({version:1,kind:"bim-local-guest-result",componentSha256:receipt.wasmSha256,bridgeSha256:expectedBridge,result,elapsedMs:performance.now()-start,maxRssKiB:process.resourceUsage().maxRSS}));}finally{clearTimeout(timer);}

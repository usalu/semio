import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { gzipSync } from "node:zlib";
import Ajv from "ajv";

const root = resolve(process.argv[2]);
const fixture = JSON.parse(await readFile(join(root,"🧪️tests","🧫️fixtures","🔣️.json"),"utf8"));
const validate = new Ajv().compile({
  type:"array", minItems:3, items:{type:"object",additionalProperties:false,required:["status","cancel"],properties:{
    status:{type:"integer",minimum:400,maximum:599},cancel:{enum:["complete","reject","pending"]},
  }},
});
assert(validate(fixture.refusedTransfers),JSON.stringify(validate.errors));
const {compilePublishedCoreModuleV1} = await import(pathToFileURL(join(root,"🟦️.ts")).href);

for (const {status,cancel} of fixture.refusedTransfers) {
  let pulls = 0, cancelled = 0;
  let release;
  const pending = new Promise(done=>{release=done;});
  const body = new ReadableStream({
    pull() { pulls++; },
    cancel() {
      cancelled++;
      if (cancel === "reject") throw Error("transport cleanup failed");
      if (cancel === "pending") return pending;
    },
  },{highWaterMark:0});
  let timer;
  try {
    await assert.rejects(Promise.race([
      compilePublishedCoreModuleV1(new Response(body,{status}),fixture.responses[0].path,fixture.grantBytes,()=>assert.fail("refused body reached the grant")),
      new Promise((_,reject)=>{timer=setTimeout(()=>reject(Error("The fetch refusal waited for body cleanup")),2000);}),
    ]),new RegExp("Component core fetch failed \\("+status+"\\)"));
    assert.equal(cancelled,1,cancel);
    assert.equal(pulls,0,cancel);
    console.log("PASS HTTP " + status + " with " + cancel + " transport cancellation");
  } finally {clearTimeout(timer);release();}
}

const wasm = Uint8Array.from(Buffer.from(fixture.coreHex,"hex"));
const expected = WebAssembly.Module.exports(await WebAssembly.compile(wasm));
for (const bytes of [wasm,Uint8Array.from(gzipSync(wasm))]) {
  const fragmented = new ReadableStream({
    start(controller) {
      controller.enqueue(bytes.subarray(0,1));
      controller.enqueue(new Uint8Array());
      controller.enqueue(bytes.subarray(1));
      controller.close();
    },
  });
  const result = await compilePublishedCoreModuleV1(new Response(fragmented),fixture.responses[0].path,undefined,()=>assert.fail("undefined grant was consulted"));
  assert.deepEqual(WebAssembly.Module.exports(result),expected);
}
console.log("PASS fragmented raw and gzip core compilation");

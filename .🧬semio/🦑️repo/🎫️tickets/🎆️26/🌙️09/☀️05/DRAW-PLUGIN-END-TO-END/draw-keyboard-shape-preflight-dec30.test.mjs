import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import { createHash } from "node:crypto";
import { once } from "node:events";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { createServer } from "node:http";
import { join, resolve } from "node:path";
import { test } from "node:test";
import { promisify } from "node:util";

test("the keyboard, clipboard and canvas retirement journeys require the exact manifest before launching",async()=>{
 const workspace=resolve("✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser");
 const script=join(workspace,"🧭️journeys.mjs");
 const generated=resolve(import.meta.dirname,"🗑️generated");
 await mkdir(generated,{recursive:true});
 const output=await mkdtemp(join(generated,"key-pin-"));
 const version="a".repeat(64),entry="assets/draw.js";
 const raw=Buffer.from(JSON.stringify({schema:"semio.release/v1",kind:"release",version,entry}));
 const sha=createHash("sha256").update(raw).digest("hex");
 const requests=[];
 const server=createServer((request,response)=>{
  requests.push(request.url);
  response.writeHead(200,{"Content-Type":"application/json"}).end(raw);
 });
 try{
  server.listen(0,"127.0.0.1");
  await once(server,"listening");
  const origin=`http://127.0.0.1:${server.address().port}/`;
  const run=(journey,locale,pins)=>promisify(execFile)("repo",[
   "tools","exec","--light","node","--",script,"--serve",origin,"--locale",locale,"--output",output,
   "--journey",journey,"--blank-start",...pins,
  ],{timeout:20000});
  const refuses=(pattern)=>error=>{
   assert.equal(error.code,1);
   assert.match(error.stderr,pattern);
   assert.doesNotMatch(error.stderr,/browserType\.launch/u);
   return true;
  };
  for (const [journey,requirePin] of [["keyboardShapeModifiers",/Keyboard shape modifiers require/],["clipboardSource",/Clipboard source requires/],["canvasRetirement",/Canvas retirement requires/]]) {
   requests.length=0;
   await assert.rejects(run(journey,"en",[]),refuses(requirePin));
   assert.deepEqual(requests,[]);
   await assert.rejects(run(journey,"de",["--release-version",version,"--manifest-sha256","b".repeat(64)]),refuses(/manifest SHA-256 changed/));
   assert.notEqual(sha,"b".repeat(64));
   assert.deepEqual(requests,["/semio-release.json"]);
  }
 }finally{
  server.close();
  await rm(output,{recursive:true,force:true});
 }
});

/** 🔒️ Verifies the isolated journey rejects a mismatched Draw receipt before browser launch. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {once} from "node:events";
import {createServer} from "node:http";
import {spawn} from "node:child_process";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
const here=dirname(fileURLToPath(import.meta.url)),version="a".repeat(64),wasm="b".repeat(64);
const manifest={schema:"semio.release/v1",kind:"release",version,entry:"assets/entry.js"};
const sha=createHash("sha256").update(JSON.stringify(manifest)).digest("hex"),seen=[];
const receipt="/🔌️plugin-modules/🖍️draw/🧾️receipt.json";
const server=createServer((request,response)=>{const path=decodeURIComponent(new URL(request.url,"http://127.0.0.1").pathname);seen.push(path);const body=path==="/semio-release.json"?manifest:path===receipt?{wasmSha256:"c".repeat(64)}:null;response.writeHead(body?200:404,{"Content-Type":"application/json"}).end(body?JSON.stringify(body):"");});
try{
 server.listen(0,"127.0.0.1");await once(server,"listening");
 const origin=`http://127.0.0.1:${server.address().port}/`;
 for(const [journey,output] of [["draw-visible-pane-raster-journey-dec30.mjs","visible-pin"],["draw-raster-handoff-journey-dec30.mjs","handoff-pin"]]){
  seen.length=0;
  const child=spawn("repo",["tools","exec","--light","node","--",join(here,journey),origin,"en",join(here,"🗑️generated",output),wasm,version,sha],{stdio:["ignore","pipe","pipe"]});
  let text="";child.stdout.on("data",data=>{text+=data});child.stderr.on("data",data=>{text+=data});
  assert.equal((await once(child,"close"))[0],1,text);assert.match(text,/served Draw component mismatch/);assert.doesNotMatch(text,/browserType\.launch/);
  assert.deepEqual(seen,["/semio-release.json",receipt]);
 }
 console.log("Both raster journeys rejected the wrong Wasm receipt before browser launch.");

}finally{server.close();}

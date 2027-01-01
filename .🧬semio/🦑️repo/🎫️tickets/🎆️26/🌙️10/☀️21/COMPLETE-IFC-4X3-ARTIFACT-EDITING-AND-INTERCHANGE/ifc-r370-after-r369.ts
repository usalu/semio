/** 🚦 Starts exact R370 qualification after R369 is verified in the physical checkout. */
import assert from "node:assert/strict";
import {resolve} from "node:path";
import {r370BrowserFingerprint} from "./ifc-r370-browser-sweep.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";

const root=import.meta.dirname,generated=resolve(root,"🗑️generated"),publication="20261231T191123834Z-23945-cfl5bd";
const pin="8a337375adb78fc2734d38d20a9ae6bf6e262454f2f0f6905248c9354c45b62a";
const prior="8b3ae78d4953dd5db45c30b3dbb63dde03b94cb3a89ca131b907ed0b4b7890d8";
const checkout="/Users/ueli/Documents/ifc.semio-tech.com";
const parent=resolve(".cache/f/runs",publication,"run.json");
const deadline=performance.now()+10_800_000;
for(;;){
 const outcome=await Bun.file(parent).json();
 assert.equal(outcome.id,publication);
 if(outcome.state!=="running"){
  assert.equal(outcome.state,"finished");assert.equal(outcome.exitCode,0);break;
 }
 assert.ok(performance.now()<deadline,"R369 publication remains in progress");
 await Bun.sleep(15_000);
}
await readPinnedStandaloneIfcSite(checkout,prior);
const registry=await r370BrowserFingerprint();
const gate=resolve(root,"ifc-r370-qualify-stage.ts");
const preflight=Bun.spawn(["repo","tools","exec","--light","bun","--",gate,"--preflight"],{stdin:"inherit",stdout:"inherit",stderr:"inherit"});
assert.equal(await preflight.exited,0);
const run=Bun.spawn(["repo","tools","exec","bun","--",resolve(root,"ifc-r370-browser-sweep.ts"),
 resolve(generated,"r370-a"),resolve(generated,"r370-auth"),pin,registry],{stdin:"inherit",stdout:"pipe",stderr:"inherit"});
const decoder=new TextDecoder();
let header="",id:string|undefined;
for await(const chunk of run.stdout){
 const text=decoder.decode(chunk,{stream:true});
 if(!id&&header.length<8192){
  header+=text;
  id=/\bRun (\d{8}T\d{9}Z-\d+-[a-z0-9]+):/u.exec(header)?.[1];
  if(id)console.log(JSON.stringify({qualification:id,registry,pin}));
 }
 process.stdout.write(text);
}
const tail=decoder.decode();
if(tail)process.stdout.write(tail);
assert.equal(await run.exited,0);
assert.ok(id,"No managed R370 qualification receipt");
const install=Bun.spawn(["repo","tools","exec","--light","bun","--",gate,id,registry,"--apply"],{stdin:"inherit",stdout:"inherit",stderr:"inherit"});
assert.equal(await install.exited,0);

/** 🔍 Verifies the physical Pages checkout after exact R352 release promotion. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";

const [staging,checkout,pin]=process.argv.slice(2);
assert.match(staging??"",/^[0-9]{8}T[0-9]{9}Z-[0-9]+-[a-z0-9]+$/u);
assert.match(pin??"",/^[0-9a-f]{64}$/u);
const ticket=import.meta.dirname,output=resolve(ticket,"🗑️generated"),stage=resolve(".cache/f/runs",staging!);
const start=performance.now();
for(;;){
  const state=JSON.parse(await readFile(resolve(stage,"run.json"),"utf8"));
  assert.equal(state.id,staging);
  if(state.state!=="running"){
    assert.equal(state.state,"finished","Pages promotion did not complete");
    assert.equal(state.exitCode,0);
    break;
  }
  assert.ok(performance.now()-start<2100000,"The promotion is still in progress");
  await Bun.sleep(8000);
}
const log=await readFile(resolve(stage,"output.log"),"utf8");
const line=log.split("\n").findLast(text=>text.startsWith('{"physical":')&&text.includes('"qualified":'));
assert.ok(line);
const check=JSON.parse(line);
assert.equal(check.physical,resolve(checkout!));
assert.equal(check.pin,pin);
assert.equal(check.qualified.files,393);
const physical=await readPinnedStandaloneIfcSite(checkout!,pin!);
assert.equal(physical.size,10);
const host=resolve(output,"ifc-webkit-download-host");
const download="wk-r352q-physical-foot-native.ifc",downloadFile=resolve(output,download);
const run=async(args:string[],env:Record<string,string|undefined>=process.env)=>{
  const child=Bun.spawn(["repo","tools","exec","--light","bun","--",...args],{env,stdin:"inherit",stdout:"inherit",stderr:"inherit"});
  assert.equal(await child.exited,0);
};
await run([resolve(ticket,"ifc4-rail-foot-webkit-run.ts"),checkout!,pin!,host,resolve(output,"wk-r352q-physical-foot-checked.ifc"),downloadFile]);
const sha=(data:Uint8Array)=>createHash("sha256").update(data).digest("hex");
const nativeHash=sha(await readFile(downloadFile));
assert.equal(nativeHash,"fe094530d40e1b0bc9e6bb0100ef9a6b47cffb9f6b55c6e28fcaaef4e5b17dd2");
await run(["test",resolve(ticket,"ifc4-rail-foot-independent.test.ts")],{...process.env,IFC_RAIL_FOOT_EXPORT:download});
const final=await readPinnedStandaloneIfcSite(checkout!,pin!);
assert.equal(final.size,physical.size);
console.log(JSON.stringify({physical:resolve(checkout!),pin,qualified:check.qualified,nativeSha256:nativeHash,assets:final.size}));

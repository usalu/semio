import {hermeticScratchRootV1} from "../../../../../../🧪️testing/🧰️toolchain/🧼️hermetic/🟦️.ts";
import {test} from "bun:test";
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync,mkdtempSync,mkdirSync,writeFileSync,rmSync} from "node:fs";
import {join,relative,resolve} from "node:path";
import {captureCargoAuthoredObservationsV1} from "../🟦️.ts";
import {readPhysicalCargoSourceV1} from "../../📖️read/🟦️.ts";
import {recheckCargoSourceDiscoveryV1} from "../../🔎️probes/👁️recheck/🟦️.ts";

const fixture=JSON.parse(readFileSync(new URL("./🔣️.json",import.meta.url),"utf8")),root=resolve("fixture"),control={signal:new AbortController().signal,remainingMilliseconds:()=>60000,publish:async()=>{},yieldContinuation:async()=>{}};
for(const row of fixture.cases)test("authored Cargo observation "+row.id,async()=>{
 const present=new Set(row.present),seen:string[]=[];
 const actual=await captureCargoAuthoredObservationsV1({root,workspace:root,cwd:root,manifests:[join(root,"crate/Cargo.toml")],args:row.args},control,async path=>{const name=relative(root,path).replaceAll("\\","/");seen.push(name);return present.has(name)?Buffer.from(name):null;});
 assert.deepEqual(seen.sort(),row.paths);assert.equal(actual.portable,row.portable);
 for(const probe of actual.probes){const name=relative(root,probe.path).replaceAll("\\","/");if(present.has(name)){assert.equal(probe.kind,"file");if(probe.kind==="file")assert.equal(probe.digest,createHash("sha256").update(name).digest("hex"));}else assert.equal(probe.kind,"absent");}
});

test("physical manifest, lock and selected config changes invalidate their captured observations",async()=>{
 const base=hermeticScratchRootV1("native-build");if(!base)throw Error("Ticket test artifact directory required");mkdirSync(base,{recursive:true});const workspace=mkdtempSync(join(base,"authored-")),manifest=join(workspace,"Cargo.toml"),config=join(workspace,".cargo/config.toml"),lock=join(workspace,"Cargo.lock");
 try{
  mkdirSync(join(workspace,".cargo"));writeFileSync(manifest,"manifest");writeFileSync(config,"config");
  const actual=await captureCargoAuthoredObservationsV1({root:workspace,workspace,cwd:workspace,manifests:[manifest],args:["build","--config",config]},control,(path,maximumBytes)=>readPhysicalCargoSourceV1(path,{version:1,root:workspace,maximumBytes,remainingFiles:1,expectedBytes:null},control));
  await recheckCargoSourceDiscoveryV1(actual.probes,()=>workspace,control);
  for(const [path,changed,original] of [[manifest,"MANIFEST","manifest"],[config,"CONFIG","config"]]){writeFileSync(path,changed);await assert.rejects(recheckCargoSourceDiscoveryV1(actual.probes,()=>workspace,control));writeFileSync(path,original);}
  writeFileSync(lock,"");await assert.rejects(recheckCargoSourceDiscoveryV1(actual.probes,()=>workspace,control));
 }finally{rmSync(workspace,{recursive:true,force:true});}
});

test("oversized authored facts omit portable evidence while other read failures propagate",async()=>{
 const selection={root,workspace:root,cwd:root,manifests:[join(root,"Cargo.toml")],args:["build"]},oversized=Object.assign(new Error("oversized"),{name:"RepoError",code:"refused",key:"process.source.read-bytes-exceeded",values:{}}),io=Error("unavailable");
 const result=await captureCargoAuthoredObservationsV1(selection,control,async path=>{if(path.endsWith("Cargo.lock"))throw oversized;return Buffer.from("x");});assert.equal(result.portable,false);assert.equal(result.probes.some(row=>row.path.endsWith("Cargo.lock")),false);
 await assert.rejects(captureCargoAuthoredObservationsV1(selection,control,async()=>{throw io;}),error=>error===io);
});

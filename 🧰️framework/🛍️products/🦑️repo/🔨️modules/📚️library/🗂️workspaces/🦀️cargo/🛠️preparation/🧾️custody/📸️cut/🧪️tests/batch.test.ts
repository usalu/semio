import {test,expect} from "bun:test";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {sha256} from "@noble/hashes/sha2.js";
import {bytesToHex} from "@noble/hashes/utils.js";
import Ajv from "ajv";
import fixture from "../../../../🧫️fixtures/📥️original-control/batch.json" with {type:"json"};
import schema from "../../../../🧫️fixtures/📥️original-control/batch.schema.json" with {type:"json"};
import {withPreparedCargoDependencyBatchV1,requireHeldCargoPreparationV1} from "../../../🟦️.ts";
import {CargoPreparationManifestChangedV1} from "../../../🔁️replan/🟦️.ts";

for(const scenario of fixture.cases)test("batch body receives coherent evidence: "+scenario,async()=>{
 expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);
 const box=mkdtempSync(join(resolve(process.env.SEMIO_TEST_ARTIFACT_DIR!),"batch-")),root=join(box,"root"),manifest=join(root,"Cargo.toml");mkdirSync(root);
 try{
  writeFileSync(manifest,'[workspace]\nmembers=["p"]\n[workspace.metadata.semio.repository]\nschema-version=1\nowner-manifests=[]\nmember-manifests=["p/Cargo.toml"]\nexclude-patterns=[]\n');mkdirSync(join(root,"p"));writeFileSync(join(root,"p/Cargo.toml"),'[package]\nname="'+fixture.package+'"\nversion="0.1.0"\n[lib]\npath="lib.rs"\n');writeFileSync(join(root,"p/lib.rs"),"");
  const routing=await import("@semio-tech/process/routing"),library=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"),{createNativeBuildCallerCapabilitiesV1}=await import(join(library,"🏗️build/📥️caller/🟦️.ts")),{nativeCallerPhaseV1}=await import(join(library,"⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts")),{cargoPreparationControlV1}=await import(join(library,"⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🛠️preparation/🟦️.ts")),caps=createNativeBuildCallerCapabilitiesV1(root,["test"],"nx",{SEMIO_BUILD_MODE:"prototype"});
  await routing.withScriptProcessEnvelope(routing.createScriptProcessEnvelope({version:1,owner:"test:batch-coherence",maximumElapsedMilliseconds:30000},caps,Date.now()),async original=>{const control=routing.createIssuedResourceControlV1(original,"test:prepare",0),phase=nativeCallerPhaseV1(original,root,control),storage={version:1 as const,directory:join(box,"cache"),leaseDirectory:join(box,"leases"),program:join(root,"program.ts")},failure=new CargoPreparationManifestChangedV1("callback failure");let updates=0,bodyCalls=0;
   const run=()=>withPreparedCargoDependencyBatchV1(storage,root,[{manifest:"Cargo.toml",packages:[]},{manifest:"Cargo.toml",packages:[fixture.package]}],phase.leaseControl,async(args,cwd)=>{if(args[0]==="update"){updates++;if(updates===2&&scenario==="manifest")writeFileSync(manifest,readFileSync(manifest,"utf8")+fixture.mutation);writeFileSync(join(cwd,"Cargo.lock"),"version = 4\n"+(updates>=2&&scenario==="lock"?fixture.mutation:""));}},async()=>"fixture-cargo",cargoPreparationControlV1(phase),async held=>{bodyCalls++;if(scenario==="callback")throw failure;const actual=bytesToHex(sha256(readFileSync(manifest))),actualLock=bytesToHex(sha256(readFileSync(join(root,"Cargo.lock"))));for(const token of held){const row=requireHeldCargoPreparationV1(token,phase.leaseControl),inputs=row.inputs.filter(input=>input.path===manifest);expect(inputs.length).toBeGreaterThan(0);expect(inputs.every(input=>input.sha256===actual)).toBe(fixture.expectedCoherent);expect(row.lock.sha256).toBe(actualLock);}});
   if(scenario==="callback")await expect(run()).rejects.toBe(failure);else await run();expect(bodyCalls).toBe(1);
  });
 }finally{rmSync(box,{recursive:true,force:true});}
},45000);

test("retained batch refuses caller-supplied overlay evidence before Cargo runs",async()=>{
 const box=mkdtempSync(join(resolve(process.env.SEMIO_TEST_ARTIFACT_DIR!),"ret-batch-")),root=join(box,"overlay");
 try{
  mkdirSync(root);
  const routing=await import("@semio-tech/process/routing"),library=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library");
  const {createNativeBuildCallerCapabilitiesV1}=await import(join(library,"🏗️build/📥️caller/🟦️.ts"));
  const {nativeCallerPhaseV1}=await import(join(library,"⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts"));
  const {cargoPreparationControlV1}=await import(join(library,"⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🛠️preparation/🟦️.ts"));
  const caps=createNativeBuildCallerCapabilitiesV1(root,["test"],"nx",{SEMIO_BUILD_MODE:"prototype"});
  await routing.withScriptProcessEnvelope(routing.createScriptProcessEnvelope({version:1,owner:"test:retained-batch",maximumElapsedMilliseconds:30000},caps,Date.now()),async original=>{
   const phase=nativeCallerPhaseV1(original,root,routing.createIssuedResourceControlV1(original,"test:retained-prepare",0));
   const storage={version:1 as const,directory:join(box,"cache"),leaseDirectory:join(box,"leases"),program:join(root,"program.ts")},commands:string[][]=[];
   await expect(withPreparedCargoDependencyBatchV1(storage,root,[{manifest:"Cargo.toml",packages:[fixture.package]}],phase.leaseControl,async(args)=>{commands.push(args);},async()=>"cargo",cargoPreparationControlV1(phase),async()=>{throw Error("forged batch ran");},{} as never)).rejects.toThrow("Actual retained Cargo preparation bridge required");
   expect(commands).toEqual([]);
  });
 }finally{rmSync(box,{recursive:true,force:true});}
},45000);

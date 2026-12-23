import {hermeticScratchRootV1} from "../../../🧪️testing/🧰️toolchain/🧼️hermetic/🟦️.ts";
import {registeredToolExecutableV1} from "../../../🧰️tools/🏃️run/🟦️.ts";
import {type CompilerAdmissionControl} from '../../../🏗️build/🎟️capacity/🟦️.ts';
import {registerIsolatedBuildTestV1} from "../../../🧪️testing/📥️invocation/🟦️.ts";
import { test, expect, spyOn } from "bun:test";
import assert from "node:assert/strict";
import { closeSync, copyFileSync, openSync, readFileSync, writeFileSync, mkdtempSync, mkdirSync, existsSync, readdirSync, realpathSync, symlinkSync, unlinkSync } from "node:fs";
import { basename, dirname, join, resolve } from "node:path";
import { spawnSync } from "node:child_process";
import { tmpdir } from "node:os";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createHash } from "node:crypto";
import {blake3} from "@noble/hashes/blake3.js";
import {sha256} from "@noble/hashes/sha2.js";
import Ajv from "ajv";
import {runCargoRelayV1} from "../🌊️relay/🟦️.ts";
import {actualCargoCompilerPlanningPortV1} from "../🕸️units/📥️capture/🟦️.ts";
import unitGraphs from "../🕸️units/🧪️tests/🧫️fixtures/🔣️.json" with {type:"json"};
import { BoundedDiagnosticsV1, buildCargoArtifacts, cargoArtifactArgumentsV1, readCargoArtifactBuildPolicyV1, withCapturedCargoArtifactsTaskV1, withCapturedCargoCompilationTaskV1, writeCompletedCargoInvocationProvenanceV1, CargoProvenanceSessionV1, portProvenanceCustodyV1, sharedProvenanceCustodyV1, type CapturedCargoArtifactsV1 } from "../🟦️.ts";
import {publishedCargoArtifactDirectoryV1} from "../📤️published/🟦️.ts";
import {cargoResolverLockViewV1,recheckCargoResolverLockV1,withCargoResolverLockV1} from "../🎯️recipe/🔒️resolver-lock/🟦️.ts";
import {withIssuedLawStorageV1,lawBuildOptionsV1,lawCompilerConfigurationV1,lawSourceBoundaryV1,type LawStorageV1} from "./🦀️cargo/🟦️.ts";
import type {ScriptInvocation} from "../../../🧭️routing/🟦️.ts";
import {CurrentPhysicalOwnerV1} from "@semio-tech/framework-filesystem/observation/current";
import {cargoDepInfoResolvedSourcesV1,decodeCargoProvenanceV1} from "../🧾️receipt/🟦️.ts";
import {createIssuedResourceControlV1,createScriptProcessEnvelope,withScriptProcessEnvelope} from "../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import{privateRepositoryWorkspaceV1}from"../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🧫️private-repository/🟦️.ts";
const repository=await privateRepositoryWorkspaceV1();


/** 🧪️ Required compiler observations fail the law before their fields are read. */
function required<T>(value:T|undefined):T{assert.ok(value!==undefined);return value;}
/** 🎯️ Actual Cargo targets remain opaque until their object shape is checked. */
function target(message:Readonly<Record<string,unknown>>):Readonly<Record<string,unknown>>{const value=message.target;assert.ok(value!==null&&typeof value==="object"&&!Array.isArray(value));return value as Readonly<Record<string,unknown>>;}

const relayInvocation = <T>(run: (invocation: any) => Promise<T>): Promise<T> => withScriptProcessEnvelope(createScriptProcessEnvelope({ version: 1, owner: "native-artifacts-test", maximumElapsedMilliseconds: 0 }, {}, Date.now()), run);
const fixtureOutput = resolve(hermeticScratchRootV1("native-build")!);
const fixtureLeaseDirectory=(mkdirSync(join(fixtureOutput,"l"),{recursive:true}),join(fixtureOutput,"l"));
function directFixtureOutput():string{
 if(fixtureOutput.length>129)throw Error("Native artifact fixture output exceeds the admitted compiler suffix path budget");
 return fixtureOutput;
}
const fixture = JSON.parse(readFileSync(new URL("🧫️fixtures/🔣️.json", import.meta.url), "utf8"));
const resourceReadSchema = JSON.parse(readFileSync(new URL("../📥️resources/🧬️schema/🔣️.json", import.meta.url), "utf8"));
const schema = JSON.parse(readFileSync(new URL("../🧬️schema/🔣️.json", import.meta.url), "utf8"));
const custodyValidate = new Ajv({ strict:true }).compile(JSON.parse(readFileSync(new URL("../🔒️custody/🧬️schema/🔣️.json", import.meta.url), "utf8")));
test("compiler custody vectors are closed by their schema", () => { expect(custodyValidate(fixture.compilerCustody)).toBe(true); });
for (const vector of fixture.compilerCustody) registerIsolatedBuildTestV1(import.meta.path, "compiler custody runs after leases and refuses native work on " + vector.id, {bodyMilliseconds:120000,scope:{kind:"body"}}, async (checkpoint) => {
    const controller = new AbortController();
    await withBuildStorageV1(controller.signal, async (held, admission) => {
      const root=mkdtempSync(join(held.root,"custody-")), manifest=join(root,"Cargo.toml"), executed=join(root,"executed");
      writeFileSync(manifest,'[package]\nname="custody"\nversion="0.1.0"\n');
      const policy={version:1 as const,mode:"prototype" as const,cwd:root,buildDirectory:join(root,"compiler"),leaseDirectory:fixtureLeaseDirectory,captureDirectory:join(root,"captures"),budgetMs:5000};
      let called=false,failure:unknown;
      const refusal=Error(vector.id),planner=actualCargoCompilerPlanningPortV1(),planningPort={...planner,async capture(..._arguments:Parameters<typeof planner.capture>):ReturnType<typeof planner.capture>{called=true;expect(controller.signal.aborted).toBe(false);if(vector.operation==="cancel")controller.abort(refusal);throw refusal;}};
      try { await buildCargoArtifacts(manifest,[],policy,lawBuildOptionsV1(held,admission,{planningPort,commandPort:{compilerIdentity:"fixture-compiler-v1",toolchainIdentity:"fixture-toolchain-v1",command:process.execPath,args:["-e","require('node:fs').writeFileSync("+JSON.stringify(executed)+",'unexpected compiler')"]}})); } catch(error) { failure=error; }
      expect(called).toBe(true);expect(failure).toBeInstanceOf(Error);expect(existsSync(executed)).toBe(false);
      if(vector.operation==="refuse")expect(String(failure)).toContain(vector.id);else expect(controller.signal.reason).toBe(refusal);checkpoint();
    });
}, new RegExp(vector.id, "u"));
test("completed Cargo provenance requires complete actual physical authority before publication",async()=>{
 const root=mkdtempSync(join(directFixtureOutput(),"p-")),started=performance.now(),signal=new AbortController(),physical=new CurrentPhysicalOwnerV1(root,{maxBytes:128*1024*1024,maxWork:65536,chunkBytes:1024*1024,cancelled:()=>signal.signal.aborted,remainingMs:()=>60000-(performance.now()-started),onProgress:row=>{}}),invocation={manifest:join(root,"Cargo.toml"),cwd:root,command:"check",args:[],buildDirectory:null,builtAtMs:Date.now(),status:0,cancelled:false,units:[],buildScripts:[]};
 for(const key of fixture.provenancePhysicalRequiredFields){const port:Partial<ReturnType<Parameters<typeof writeCompletedCargoInvocationProvenanceV1>[4]>>={control:physical.control,read:(path:string)=>physical.read(path),digest:(path:string)=>physical.digest(path),measure:(path:string)=>physical.measure(path),directoryEntries:(path:string)=>physical.directoryEntries(path),checkpoint:()=>physical.checkpoint(),recheck:()=>physical.recheck()};assert.ok(key in port);delete port[key as keyof typeof port];const receipt=join(root,key+".json"),result=writeCompletedCargoInvocationProvenanceV1(receipt,invocation,new Map(),root,()=>port as ReturnType<Parameters<typeof writeCompletedCargoInvocationProvenanceV1>[4]>);expect(result).toBeInstanceOf(Promise);await expect(result).rejects.toThrow();expect(existsSync(receipt)).toBe(false);}
});
test("actual physical owner rechecks originally absent compiler inputs before publication",async()=>{
 const root=mkdtempSync(join(directFixtureOutput(),"a-")),path=join(root,fixture.provenanceAbsentInput.path),started=performance.now(),signal=new AbortController(),physical=new CurrentPhysicalOwnerV1(root,{maxBytes:128*1024*1024,maxWork:65536,chunkBytes:1024*1024,cancelled:()=>signal.signal.aborted,remainingMs:()=>60000-(performance.now()-started),onProgress:row=>{}});expect(await physical.read(path)).toBeUndefined();writeFileSync(path,fixture.provenanceAbsentInput.bytes);expect(Bun.file(path).size).toBe(Buffer.byteLength(fixture.provenanceAbsentInput.bytes));await expect(physical.recheck()).rejects.toThrow();
});
test("native artifact policy is explicit and schema-first", () => {
  const validate = new Ajv({strict:true}).compile(schema);
  expect(validate(fixture.policy)).toBe(true);
  expect(readCargoArtifactBuildPolicyV1({SEMIO_CARGO_ARTIFACT_POLICY:JSON.stringify(fixture.policy)},fixture.policy.cwd)).toEqual(fixture.policy);
  for(const mutation of [{...fixture.policy,budgetMs:-1},{...fixture.policy,leaseDirectory:"relative"},{...fixture.policy,extra:true}]){expect(validate(mutation)).toBe(false);expect(()=>readCargoArtifactBuildPolicyV1({SEMIO_CARGO_ARTIFACT_POLICY:JSON.stringify(mutation)},fixture.policy.cwd)).toThrow();}
  expect(()=>readCargoArtifactBuildPolicyV1({},fixture.policy.cwd)).toThrow();
  expect(()=>readCargoArtifactBuildPolicyV1({SEMIO_CARGO_ARTIFACT_POLICY:JSON.stringify(fixture.policy)},"/foreign")).toThrow();
});
for(const vector of fixture.vectors){const name=`captured native artifacts: ${vector.id}`,body=async(checkpoint:()=>void)=>{const control=new AbortController();await withBuildStorageV1(control.signal,async(held,admission)=>{
  const witnessed=vector.consumedSource!==undefined,packageName=witnessed?"f":"fixture";
  const root=witnessed?held.root:mkdtempSync(join(held.root,"n-")),source=join(root,"owner"),emitted=join(root,"b","emitted");mkdirSync(source);mkdirSync(emitted,{recursive:true});
  const manifest=join(source,"Cargo.toml");writeFileSync(manifest,`[workspace]\n[package]\nname="${packageName}"\nversion="0.1.0"\nedition="2021"\n[[bin]]\nname="${packageName}"\npath="main.rs"\n`);writeFileSync(join(source,"Cargo.lock"),`version=4\n[[package]]\nname="${packageName}"\nversion="0.1.0"\n`);
  for(const file of fixture.files)writeFileSync(join(emitted,file.name),Buffer.from(file.hex,"hex"),{mode:0o700});
  writeFileSync(join(emitted, fixture.files[0].name + ".d"), "fixture: main.rs\n");
  const sourcePath=join(source,"main.rs");writeFileSync(sourcePath,"fn main() {}\n");
  const primary={reason:"compiler-artifact",manifest_path:manifest,package_id:`path+${pathToFileURL(source).href}#${packageName}@0.1.0`,target:{kind:["bin"],name:packageName,src_path:sourcePath},filenames:[join(emitted,fixture.files[0].name)],executable:join(emitted,fixture.files[0].name)};
  const compilerRuns = join(root, "calls");
  const staleCompletion = join(root, "stale-completion");
  const observationOutput = vector.observationOutput ? {version:1 as const,directory:join(root,"b","semio-cargo-observations","result")} : undefined;
  const published = observationOutput?.directory ?? publishedCargoArtifactDirectoryV1(held.storage.backing.root,manifest,"prototype");
  const publishedPath = join(published,fixture.files[0].name);
  let consumerRuns = 0, receipts = 0;
  const editPath = vector.replacementLock===undefined ? sourcePath : join(source,"Cargo.lock");
  const replacement = vector.replacementLock ?? vector.replacementSource;
  const emit = 'process.stdout.write(' + JSON.stringify(JSON.stringify(primary) + "\n") + ')';
  const measureRuns = 'const fs=require("node:fs");const first=!fs.existsSync(' + JSON.stringify(compilerRuns) + ');fs.appendFileSync(' + JSON.stringify(compilerRuns) + ',"x");';
  const editSource=`fs.writeFileSync(${JSON.stringify(sourcePath)},${JSON.stringify(replacement)});`;
  if(vector.consumedSource!==undefined){
    const consumed=Buffer.from(vector.consumedSource),checksum=Buffer.from(blake3(consumed)).toString("hex");
    writeFileSync(primary.executable+".d",`${primary.executable}: ${sourcePath}\n# checksum:blake3=${checksum} file_len:${consumed.byteLength} ${sourcePath}\n`);
  }
  const compiler = vector.mode === "wait" ? measureRuns + "setInterval(()=>{},1000)"
    : vector.mode === "empty" ? 'process.stdout.write("compiler empty\\n")'
    : vector.mode === "fail" ? measureRuns + "process.exit(19)"
    : vector.mode === "source-edit" ? measureRuns + "if(first){fs.writeFileSync(" + JSON.stringify(sourcePath) + "," + JSON.stringify(vector.replacementSource) + ");process.exit(19);}" + emit
    : vector.mode === "running-source-edit" ? measureRuns + `if(first){${editSource}setTimeout(()=>{fs.writeFileSync(${JSON.stringify(staleCompletion)},"linked");${emit};},${vector.finishDelayMs});}else{${emit};}`
    : vector.mode === "planning-source-edit" ? measureRuns + emit
    : vector.mode === "verified-source-edit" ? measureRuns+emit+`;setTimeout(()=>{${editSource}setTimeout(()=>{},1000);},1000)`
    : vector.mode === "verified-source-edit-before-announcement" ? measureRuns+editSource+`setTimeout(()=>{${emit};},1600)`
    : vector.mode === "successful-source-edit" ? measureRuns
      + "if(fs.existsSync(" + JSON.stringify(publishedPath) + ")) throw Error('stale attempt published its output');"
      + "if(first)fs.writeFileSync(" + JSON.stringify(editPath) + "," + JSON.stringify(replacement) + ");"
      + "fs.writeFileSync(" + JSON.stringify(primary.executable) + ", Buffer.from(first?"
      + JSON.stringify(vector.staleArtifact) + ":" + JSON.stringify(fixture.files[0].hex) + ",'hex'));" + emit
    : emit;
  const policy={version:1 as const,mode:"prototype" as const,compilerConfiguration:lawCompilerConfigurationV1(root),cwd:source,buildDirectory:join(root,"b"),leaseDirectory:fixtureLeaseDirectory,captureDirectory:join(root,witnessed?"c":"captures"),budgetMs:120000};
  const packageId = primary.package_id;
  const fixtureUnit = unitGraphs.cases[0]!.units[0]!;
  const graph = { version: 1, roots: [0], units: [{
    ...fixtureUnit, pkg_id: packageId, target: { ...fixtureUnit.target, name:packageName, kind: ["bin"], crate_types: ["bin"], src_path: sourcePath },
    profile: { ...fixtureUnit.profile, ...(witnessed?{name:"r"}:{}), incremental: false }, platform: null, features: [],
  }] };
  const metadata = { workspace_root: source, packages: [{
    ...Object.fromEntries(["description", "homepage", "repository", "license", "license_file", "rust_version", "readme"].map(field => [field, null])),
    id: packageId, name:packageName, version: "0.1.0", manifest_path: manifest, source: null, authors: [],
  }] };
  let graphCaptures = 0;
  const fixtureInputs = {
    planningPort: {
      async capture(_program: string, args: readonly string[]) {
        if (args[0] === "metadata") return metadata;
        if (args.includes("--unit-graph")) {
          if (++graphCaptures === vector.editOnGraphCapture) writeFileSync(editPath, replacement);
          return graph;
        }
        return {};
      },
      async cfg() { return []; },
      async compiler() { return { program: process.execPath, digest: "0".repeat(64), hostTriple: fixtureUnit.platform!, cargoProgram: process.execPath }; },
      async sourceInputs() { return []; },
    },
    sourcePort: {
      async cfg() { return []; },
      async read(path: string) { return existsSync(path) ? readFileSync(path) : null; },
      async recheck() {},
    },
  };
  const cancel = vector.mode === "wait" ? setInterval(() => {
    if (existsSync(compilerRuns)) control.abort();
  }, 20) : undefined;
  const consume=(capture:CapturedCargoArtifactsV1)=>withCapturedCargoArtifactsTaskV1(capture,async view=>{
    consumerRuns++;
    const observation=decodeCargoProvenanceV1(view.observation);
    const staged=observation.units.flatMap(unit=>unit.artifacts).find(row=>row.stagedPath===publishedPath);
    const bytes=Buffer.from(fixture.files[0].hex,"hex");
    expect(staged?.stagedSha256).toBe(createHash("sha256").update(bytes).digest("hex"));
    expect(readFileSync(view.files.get(fixture.files[0].name)!)).toEqual(bytes);
    expect(readFileSync(publishedPath)).toEqual(bytes);
    const changed=observation.units.flatMap(unit=>unit.inputs).find(input=>input.path===editPath)??observation.invocationInputs.find(input=>input.path===editPath);
    const observedSource=vector.consumedSource??replacement;
    expect(changed?.sha256).toBe(Buffer.from(sha256(Buffer.from(observedSource))).toString("hex"));
    if(vector.retainCompilationBytes!==undefined)await withCapturedCargoCompilationTaskV1(capture,async compilation=>{
      expect(compilation.observationSha256).toBe(view.observationSha256);
      const index=JSON.parse(readFileSync(compilation.files.get("index.json")!.path,"utf8"));
      const retained=index.files.find((row:{source:string})=>row.source===primary.executable);
      expect(retained.sha256).toBe(staged?.stagedSha256);
      expect(readFileSync(compilation.files.get(retained.path)!.path)).toEqual(bytes);
      if(vector.consumedSource!==undefined){
        const input=index.files.find((row:{source:string})=>row.source===sourcePath);
        expect(readFileSync(compilation.files.get(input.path)!.path,"utf8")).toBe(observedSource);
        expect(input.sha256).toBe(Buffer.from(await crypto.subtle.digest("SHA-256",Buffer.from(observedSource))).toString("hex"));
      }
    });
  });
  const observed=vector.consumerRuns===undefined ? {} : {consume,provenance:(path:string)=>{receipts++;expect(existsSync(path)).toBe(true);}};
  let failure:unknown;
  try{
    await buildCargoArtifacts(manifest,[],policy,lawBuildOptionsV1(held,admission,{...fixtureInputs,...observed,...(observationOutput?{observationOutput}:{}),retainCompilationBytes:vector.retainCompilationBytes,retainConsumedSources:vector.consumedSource!==undefined,commandPort:{compilerIdentity:"fixture-compiler-v1",toolchainIdentity:"fixture-toolchain-v1",command:process.execPath,args:["-e",compiler]}}));
  }catch(error){failure=error;}finally{clearInterval(cancel);}
  if(vector.accepted){expect(failure).toBeUndefined();const bytes=readFileSync(publishedPath);expect(bytes.toString("hex")).toBe(fixture.files[0].hex);expect(createHash("sha256").update(bytes).digest("hex")).toBe(Buffer.from(await crypto.subtle.digest("SHA-256",Buffer.from(fixture.files[0].hex,"hex"))).toString("hex"));}else{expect(failure).toBeInstanceOf(Error);expect(existsSync(join(publishedCargoArtifactDirectoryV1(held.storage.backing.root,manifest,"prototype"),fixture.files[0].name))).toBe(false);}
  if (vector.graphCaptures !== undefined) expect(graphCaptures).toBe(vector.graphCaptures);
  if (vector.compilerRuns !== undefined) expect(readFileSync(compilerRuns, "utf8").length).toBe(vector.compilerRuns);
  if (vector.staleCompletion !== undefined) expect(existsSync(staleCompletion)).toBe(vector.staleCompletion);
  if (vector.consumerRuns !== undefined) {expect(consumerRuns).toBe(vector.consumerRuns);expect(receipts).toBe(vector.consumerRuns);}
  if (vector.expectedFailure !== undefined) expect(String(failure)).toContain(vector.expectedFailure);
  if (replacement !== undefined) expect(readFileSync(editPath, "utf8")).toBe(replacement);
  expect(existsSync(policy.captureDirectory) ? readdirSync(policy.captureDirectory) : []).toEqual([]);checkpoint();
});};if(vector.accepted)test(name,()=>body(()=>undefined),120000);else registerIsolatedBuildTestV1(import.meta.path,name,{bodyMilliseconds:120000,scope:{kind:"body"}},body,/native-build\.cargo-(artifact-build|emitted-no-final-artifacts-for)|Cargo (artifact build failed|emitted no final artifacts)|Cancel|cancel|abort/u);}

test("actual Cargo artifact capture executes the compiler's retained executable and records its sources",async()=>{const stop=new AbortController();await withBuildStorageV1(stop.signal,async(held,admission,invocation)=>{
 const root=mkdtempSync(join(held.root,"c-")),source=join(root,"owner");mkdirSync(source);const artifacts=join(held.root,"artifacts");mkdirSync(artifacts);
 const dependency=join(source,"dependency");mkdirSync(dependency);const dependencyPackage=join(dependency,"package/rust");mkdirSync(dependencyPackage,{recursive:true});mkdirSync(join(source,"entry"));mkdirSync(join(source,"scripts"));const dependencySource=join(dependencyPackage,"lib.rs");writeFileSync(join(dependencyPackage,"Cargo.toml"),`[package]\nname=${JSON.stringify(fixture.cargo.dependency.name)}\nversion="0.0.0"\nedition="2021"\n[lib]\npath="nested/../lib.rs"\n`);mkdirSync(join(dependencyPackage,"nested"));writeFileSync(dependencySource,fixture.cargo.dependency.source);
 const manifest=join(source,"Cargo.toml"),main=join(source,"main.rs"),published=publishedCargoArtifactDirectoryV1(held.storage.backing.root,manifest,"prototype");writeFileSync(manifest,`[workspace]\n[profile.prototype]\ninherits="dev"\nincremental=true\n[package]\nname=${JSON.stringify(fixture.cargo.name)}\nversion="0.0.0"\nedition="2021"\nbuild="scripts/../build.rs"\n[[bin]]\nname=${JSON.stringify(fixture.cargo.name)}\npath="entry/../main.rs"\n${fixture.cargo.featureDefinitions}\n[dependencies]\n${fixture.cargo.dependency.name}={path="dependency/package/rust"}\n`);const resourceDirectory=join(source,"observed-inputs");mkdirSync(resourceDirectory);const resourceSource=join(resourceDirectory,"observed-resource.txt");writeFileSync(resourceSource,fixture.cargo.resourceInput);const resourceOwner=join(source,"actual_resource_owner.rs"),resourceUrl=new URL("../📥️resources/🦀️.rs",import.meta.url);writeFileSync(resourceOwner,readFileSync(fileURLToPath(resourceUrl),"utf8").replace('#[path = "../../../../🔏️hash/🦀️.rs"]','#[path = "content_hash.rs"]'));copyFileSync(fileURLToPath(new URL("../../../../🔏️hash/🦀️.rs",resourceUrl)),join(source,"content_hash.rs"));const resourceScript=`#[path=${JSON.stringify(resourceOwner)}] mod actual_resource_owner;\n${fixture.cargo.buildScript.replace("let out=",`println!("cargo:rustc-env=${fixture.cargo.compilerResourceEnv}={}",std::env::var("SEMIO_COMPILER_RESOURCE_ROOT").unwrap_or_default());let out=`).replace("std::fs::write(out.join", `let mut observed=actual_resource_owner::ResourceObservationsV1::default();let source=std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("observed-inputs");let _entries=observed.read_dir(&source).unwrap();let input=source.join("observed-resource.txt");let _bytes=observed.read(&input).unwrap();let copied=out.join("observed-copy.txt");std::fs::copy(&input,&copied).unwrap();observed.copied(&input,&copied);observed.finish(&out);std::fs::write(out.join`)}`;writeFileSync(join(source,"build.rs"),resourceScript);writeFileSync(main,`fn main(){assert_eq!(nat_dependency::marker(),${JSON.stringify(fixture.cargo.dependency.value)});assert_eq!(include_str!(concat!(env!("OUT_DIR"),"/${fixture.cargo.buildResource}")),env!("${fixture.cargo.buildEnv[0]}"));print!(${JSON.stringify(fixture.cargo.stdout)});}`);
 const compilerConfiguration=join(source,"compiler.toml");
 writeFileSync(compilerConfiguration,fixture.cargo.compilerConfiguration);
 const policy={version:1 as const,mode:"prototype" as const,compilerConfiguration,cwd:source,buildDirectory:join(root,"compiler"),leaseDirectory:fixtureLeaseDirectory,captureDirectory:join(root,"captures"),budgetMs:120000};
 const locked=spawnSync(registeredToolExecutableV1("cargo"),["generate-lockfile","--offline","--manifest-path",manifest],{cwd:source,encoding:"utf8",timeout:10000});expect(locked.status).toBe(0);
 let ownReceipt="";const messages:any[]=[];const originalWrite=process.stdout.write;
 process.stdout.write=function(chunk:any,...args:any[]){try{const message=JSON.parse(String(chunk));if(message.reason==="compiler-artifact"||message.reason==="build-script-executed")messages.push(message);}catch{}return (originalWrite as any).call(this,chunk,...args);};
 try{await buildCargoArtifacts(manifest,["--bin",fixture.cargo.name],policy,lawBuildOptionsV1(held,admission,{sourcesRecord:"sources.json",provenance:path=>{ownReceipt=path;},environment:{SEMIO_TEST_ARTIFACT_DIR:artifacts}}));}finally{process.stdout.write=originalWrite;}
 const artifact=messages.find(message=>message.target?.src_path && resolve(message.target.src_path)===main);expect(artifact).toBeDefined();expect(artifact.features).toEqual(fixture.cargo.features);expect(artifact.target.kind).toEqual(["bin"]);expect(artifact.profile.test).toBe(false);
 const build=messages.find(message=>message.reason==="build-script-executed"&&message.package_id===artifact.package_id);expect(build).toBeDefined();expect(build.cfgs).toEqual([fixture.cargo.buildCfg]);expect(build.env).toContainEqual(fixture.cargo.buildEnv);expect(build.env).toContainEqual([fixture.cargo.compilerResourceEnv,join(policy.buildDirectory,"semio-compiler-resources")]);expect(build.out_dir.startsWith(policy.buildDirectory)).toBe(true);
 const binary=join(published,fixture.cargo.name+(process.platform==="win32"?".exe":"")),result=spawnSync(binary,[],{encoding:"utf8"});expect(result.status).toBe(0);expect(result.stdout).toBe(fixture.cargo.stdout);
 const record=JSON.parse(readFileSync(join(published,"sources.json"),"utf8"));expect(record.sources).toContain(main);expect(record.sources).toContain(join(build.out_dir,fixture.cargo.buildResource));
 const independent=spawnSync(registeredToolExecutableV1("cargo"),["run","--offline","--manifest-path",manifest,"--quiet","--target-dir",join(root,"oracle")],{cwd:source,encoding:"utf8",env:{...process.env,CARGO_BUILD_BUILD_DIR:join(root,"oracle-build")},timeout:10000});expect(independent.status).toBe(0);expect(independent.stdout).toBe(result.stdout);
 const receiptName=basename(ownReceipt);expect(receiptName).toBeDefined();
 const receipt=decodeCargoProvenanceV1(readFileSync(join(artifacts,receiptName!),"utf8"));expect(receipt.manifest).toBe(manifest);expect(receipt.status).toBe(0);expect(receipt.compilerResourceRoot).toBe(join(policy.buildDirectory,"semio-compiler-resources"));expect(receipt.compilerResources).toEqual([]);expect(receipt.units.every((row:any)=>row.inputs.every((input:any)=>input.kind==="file"))).toBe(true);
 const unit=receipt.units.find((row:any)=>resolve(row.message.target.src_path)===main);assert.ok(unit);expect(unit.message).toEqual(artifact);expect(unit.depInfo.length).toBeGreaterThan(0);expect(unit.depInfo.some((row:any)=>row.sources.some((source:string)=>source.includes(fixture.cargo.buildResource)))).toBe(true);expect(unit.depInfo.every((row:any)=>/^[0-9a-f]{64}$/u.test(row.sha256)&&row.checksums.every((checksum:any)=>/^[0-9a-f]{64}$/u.test(checksum.blake3)))).toBe(true);
 expect(required(unit.inputs.find(row=>row.path===main)).sha256).toBe(createHash("sha256").update(readFileSync(main)).digest("hex"));
 const generated=join(build.out_dir,fixture.cargo.buildResource),generatedBytes=readFileSync(generated);
 expect(required(unit.inputs.find(row=>row.path===generated)).sha256).toBe(createHash("sha256").update(generatedBytes).digest("hex"));
 expect(unit.depInfo.flatMap(row=>row.checksums).find(row=>row.path===generated)).toEqual({path:generated,blake3:Buffer.from(blake3(generatedBytes)).toString("hex"),length:generatedBytes.length});
 const dependencyUnit=required(receipt.units.find((row:any)=>resolve(row.message.target.src_path)===dependencySource));expect(target(dependencyUnit.message).kind).toEqual(["lib"]);expect(dependencyUnit.depInfo.length).toBeGreaterThan(0);expect(required(dependencyUnit.inputs.find(row=>row.path===dependencySource)).sha256).toBe(createHash("sha256").update(readFileSync(dependencySource)).digest("hex"));expect(dependencyUnit.artifacts.every((row:any)=>typeof row.sha256==="string")).toBe(true);
 const retained=required(unit.artifacts.find(row=>row.stagedPath===binary));expect(retained.sha256).toBe(createHash("sha256").update(readFileSync(binary)).digest("hex"));expect(retained.stagedSha256).toBe(retained.sha256);expect(receipt.buildScripts).toContainEqual(build);
 const resources=required(receipt.buildResources.find(row=>row.package_id===build.package_id&&row.out_dir===build.out_dir));expect(resources.sha256).toBe(createHash("sha256").update(readFileSync(resources.path)).digest("hex"));expect(Object.hasOwn(resources,"text")).toBe(false);expect(resources.resources.map((row:any)=>row.input.kind)).toEqual(["directory","read","copy"]);
 const directory=required(resources.resources[0]);expect(directory.input.entries).toEqual(directory.observedEntries);const resourceSha=createHash("sha256").update(readFileSync(resourceSource)).digest("hex");for(const row of resources.resources.slice(1)){expect(row.input.path).toBe(resourceSource);expect(row.sha256).toBe(resourceSha);if(row.input.kind==="read"){expect(row.input.bytes).toBe(Buffer.byteLength(fixture.cargo.resourceInput));expect(row.input.sha256).toBe(resourceSha);expect(row.sourceExact).toBe(true);expect(Object.hasOwn(row.input,"output")).toBe(false);expect(Object.hasOwn(row,"outputSha256")).toBe(false);}else{expect(row.outputSha256).toBe(resourceSha);assert.ok(typeof row.input.output==="string");expect(readFileSync(row.input.output,"utf8")).toBe(fixture.cargo.resourceInput);}}expect(readdirSync(build.out_dir).some((name:string)=>name.startsWith("semio-runtime-resource-read-"))).toBe(false);
 const relayArgs=["check","--locked","--profile",fixture.policy.mode,`--manifest-path=${manifest}`,"--features","component-guest","--message-format=json"],relayCompilerArgs=cargoArtifactArgumentsV1(relayArgs,policy),relayBefore=new Set(readdirSync(artifacts));
 const relayRequest={version:1 as const,cwd:root,command:"cargo" as const,args:relayArgs,manifests:[manifest],preparation:"none" as const};
 const relayPolicy={...policy,cwd:root,budgetMs:0},targetDirectory=join(root,"relay-target");
 const relayOperation={invocation,control:admission,storage:held.storage,sourceBoundary:lawSourceBoundaryV1,environment:{...process.env,...held.environment,SEMIO_TEST_ARTIFACT_DIR:artifacts,CARGO_TARGET_DIR:targetDirectory},onProgress:()=>{},maximumOutputBytes:536870912,targetDirectory,mirrorDirectory:artifacts};
 const sibling=createIssuedResourceControlV1(invocation,"law:unrelated-relay",0);
 await expect(runCargoRelayV1(relayRequest,relayPolicy,{...relayOperation,control:sibling})).rejects.toThrow("Original issued native storage reservation required");
 expect(new Set(readdirSync(artifacts))).toEqual(relayBefore);
 expect(await runCargoRelayV1(relayRequest,relayPolicy,relayOperation)).toBe(0);
 const relayPath=readdirSync(artifacts).find(name=>!relayBefore.has(name)&&name.startsWith("cargo-unit-provenance-cargo-relay-"));expect(relayPath).toBeDefined();const relay=decodeCargoProvenanceV1(readFileSync(join(artifacts,relayPath!),"utf8"));expect(relay.args).toEqual(relayCompilerArgs);expect(relay.cwd).toBe(root);expect(relay.manifest).toBe(manifest);expect(relay.status).toBe(0);expect(relay.units.length).toBeGreaterThan(0);expect(required(relay.units.find((row:any)=>resolve(row.message.target.src_path)===main)).message.features).toEqual(fixture.cargo.features);expect(relay.units.every((row:any)=>row.depInfo.length>0)).toBe(true);expect(relay.units.every((row:any)=>row.depInfo.every((row:any)=>row.baseDirectory===source))).toBe(true);expect(relay.units.every((row:any)=>row.inputs.every((row:any)=>typeof row.sha256==="string"))).toBe(true);expect(required(required(relay.units.find((row:any)=>resolve(row.message.target.src_path)===dependencySource)).inputs.find(row=>row.path===dependencySource)).sha256).toBe(createHash("sha256").update(readFileSync(dependencySource)).digest("hex"));expect(relay.buildScripts.length).toBe(1);expect(relay.buildScripts[0].env).toContainEqual([fixture.cargo.compilerResourceEnv,join(policy.buildDirectory,"semio-compiler-resources")]);expect(relay.buildResources.length).toBe(1);expect(required(relay.buildResources[0]).resources.map((row:any)=>row.input.kind)).toEqual(["directory","read","copy"]);for(const row of required(relay.buildResources[0]).resources.slice(1)){expect(row.sha256).toBe(resourceSha);if(row.input.kind==="read"){expect(row.sourceExact).toBe(true);expect(row.input.sha256).toBe(resourceSha);expect(Object.hasOwn(row.input,"output")).toBe(false);}else expect(row.outputSha256).toBe(resourceSha);}

 const ledger=join(policy.buildDirectory,"semio-cargo-provenance"),durableNative=join(ledger,receiptName!),durableRelay=join(ledger,relayPath!);expect(decodeCargoProvenanceV1(readFileSync(durableNative,"utf8"))).toEqual(receipt);expect(decodeCargoProvenanceV1(readFileSync(durableRelay,"utf8"))).toEqual(relay);unlinkSync(join(artifacts,receiptName!));unlinkSync(join(artifacts,relayPath!));expect(decodeCargoProvenanceV1(readFileSync(durableNative,"utf8"))).toEqual(receipt);expect(decodeCargoProvenanceV1(readFileSync(durableRelay,"utf8"))).toEqual(relay);expect(readdirSync(ledger).filter((name:string)=>name.endsWith(".tmp"))).toEqual([]);
 const ledgerBefore=new Set(readdirSync(ledger));expect(await runCargoRelayV1(relayRequest,relayPolicy,{...relayOperation,environment:{...relayOperation.environment,SEMIO_TEST_ARTIFACT_DIR:undefined},mirrorDirectory:null})).toBe(0);const noTicketName=readdirSync(ledger).find(name=>!ledgerBefore.has(name));expect(noTicketName).toBeDefined();const noTicket=decodeCargoProvenanceV1(readFileSync(join(ledger,noTicketName!),"utf8"));expect(noTicket.args).toEqual(relayCompilerArgs);expect(noTicket.status).toBe(0);expect(noTicket.units.length).toBe(3);expect(noTicket.buildResources.length).toBe(1);expect(existsSync(join(artifacts,noTicketName!))).toBe(false);
 const nativeBefore=new Set(readdirSync(ledger));await buildCargoArtifacts(manifest,["--bin",fixture.cargo.name],policy,lawBuildOptionsV1(held,admission));const noTicketNativeName=readdirSync(ledger).find(name=>!nativeBefore.has(name));expect(noTicketNativeName).toBeDefined();const noTicketNative=decodeCargoProvenanceV1(readFileSync(join(ledger,noTicketNativeName!),"utf8"));expect(noTicketNative.status).toBe(0);expect(noTicketNative.units.length).toBe(3);expect(noTicketNative.buildResources.length).toBe(1);expect(noTicketNative.units.some((row:any)=>row.artifacts.some((file:any)=>file.stagedPath===binary))).toBe(true);expect(existsSync(join(artifacts,noTicketNativeName!))).toBe(false);expect(required(noTicketNative.invocationInputs.find(row=>row.path===manifest)).sha256).toBe(createHash("sha256").update(readFileSync(manifest)).digest("hex"));expect(required(noTicketNative.invocationInputs.find(row=>row.path===join(source,"Cargo.lock"))).sha256).toBe(createHash("sha256").update(readFileSync(join(source,"Cargo.lock"))).digest("hex"));expect(noTicketNative.invocationInputs.some((row:any)=>row.path.endsWith("/.cargo/config.toml"))).toBe(true);
 expect(existsSync(policy.captureDirectory) ? readdirSync(policy.captureDirectory) : []).toEqual([]);
});}, 120_000);

test("original Cargo publication oracle preserves private final outputs and shared intermediates",async()=>{ const {testCargoArtifactPublication}=await import("./📦️publication/🟦️.ts");await testCargoArtifactPublication(hermeticScratchRootV1("native-build")!); },120000);

test("actual Cargo retains the owned resolver lock while the live workspace lock changes during execution",async()=>{
 await withBuildStorageV1(new AbortController().signal,async(held,admission)=>{
  const law=fixture.ownedResolverLock,root=mkdtempSync(join(held.root,"l-")),cwd=join(root,"s"),peer=join(cwd,"peer"),owner=join(cwd,"o","t");
  mkdirSync(peer,{recursive:true});
  mkdirSync(owner,{recursive:true});
  const manifest=join(owner,"Cargo.toml"),live=join(cwd,"Cargo.lock"),unrelated=join(dirname(owner),"Cargo.lock"),captureDirectory=join(root,"c");
  const unrelatedLock=`version = 4\n\n[[package]]\nname = "${law.ancestorPackage}"\nversion = "${law.version}"\n`;
  writeFileSync(join(cwd,"Cargo.toml"),`[workspace]\nmembers = ["o/t", "peer"]\nresolver = "2"\n[profile.prototype]\ninherits = "dev"\n`);
  writeFileSync(manifest,`[package]\nworkspace = "../.."\nname = "${law.tool}"\nversion = "${law.version}"\nedition = "2021"\n[[bin]]\nname = "${law.tool}"\npath = "main.rs"\n`);
  writeFileSync(unrelated,unrelatedLock);
  writeFileSync(join(peer,"Cargo.toml"),`[package]\nname = "${law.peer}"\nversion = "${law.version}"\nedition = "2021"\n[lib]\npath = "lib.rs"\n`);
  writeFileSync(join(peer,"lib.rs"),"");
  writeFileSync(join(owner,"main.rs"),`fn main(){ print!("{}", ${JSON.stringify(law.stdout)}); }\n`);
  writeFileSync(join(owner,"build.rs"),`use std::io::Write; fn main(){ let mut lock=std::fs::OpenOptions::new().append(true).open("../../Cargo.lock").unwrap(); writeln!(lock,"{}", ${JSON.stringify(law.edit)}).unwrap(); }\n`);
  const environment={...process.env,RUSTC:"rustc",RUSTC_WRAPPER:"",RUSTC_WORKSPACE_WRAPPER:""};
  const cargo=registeredToolExecutableV1("cargo");
  expect(spawnSync(cargo,["generate-lockfile","--offline","--manifest-path",manifest],{cwd,env:environment,encoding:"utf8"}).status).toBe(0);
  const metadata=spawnSync(cargo,["metadata","--offline","--locked","--no-deps","--format-version","1","--manifest-path",manifest],{cwd,env:environment,encoding:"utf8"});
  expect(metadata.status).toBe(0);
  expect(JSON.parse(metadata.stdout).workspace_root).toBe(cwd);
  const original=readFileSync(live),digest=Buffer.from(await crypto.subtle.digest("SHA-256",new Uint8Array(original))).toString("hex");
  const policy={version:1 as const,mode:"prototype" as const,cwd,buildDirectory:join(root,"b"),leaseDirectory:fixtureLeaseDirectory,captureDirectory,budgetMs:120000};
  let path="",consumed=false;
  await buildCargoArtifacts(manifest,["--bin",law.tool],policy,lawBuildOptionsV1(held,admission,{
   environment:{RUSTC:"rustc",RUSTC_WRAPPER:"",RUSTC_WORKSPACE_WRAPPER:""},retainCompilationBytes:134217728,retainConsumedSources:true,pinWorkspaceLock:true,
   consume:capture=>withCapturedCargoArtifactsTaskV1(capture,async artifact=>withCapturedCargoCompilationTaskV1(capture,async compilation=>{
    expect(readFileSync(live,"utf8")).toContain(law.edit);
    const receipt=decodeCargoProvenanceV1(artifact.observation),index=JSON.parse(readFileSync(compilation.files.get("index.json")!.path,"utf8"));
    const override=required(receipt.args.find(arg=>arg.startsWith("resolver.lockfile-path=")));
    path=JSON.parse(override.slice("resolver.lockfile-path=".length));
    expect(path).not.toBe(live);
    expect(receipt.invocationInputs.find(row=>row.path===path)?.sha256).toBe(digest);
    expect(receipt.invocationInputs.some(row=>row.path===live)).toBe(false);
    expect(receipt.invocationInputs.some(row=>row.path===unrelated)).toBe(false);
    const stored=required(index.files.find((row:{source:string})=>row.source===path));
    expect(readFileSync(compilation.files.get(stored.path)!.path)).toEqual(original);
    const binary=required(artifact.files.get(law.tool+(process.platform==="win32"?".exe":"")));
    expect(spawnSync(binary,[],{encoding:"utf8"}).stdout).toBe(law.stdout);
    writeFileSync(unrelated,unrelatedLock+law.ancestorEdit+"\n");
    await compilation.recheck();
    consumed=true;
   })),
  }));
  expect(consumed).toBe(true);
  expect(readFileSync(unrelated,"utf8")).toContain(law.ancestorEdit);
  expect(existsSync(path)).toBe(false);
  let refusedPath="";
  await expect(withCargoResolverLockV1(cwd,captureDirectory,[law.tool],held.storage,admission,async snapshot=>{
   const view=cargoResolverLockViewV1(snapshot,admission);
   refusedPath=view.path;
   const initial=readFileSync(live,"utf8");
   expect(view.digest).toBe(createHash("sha256").update(initial).digest("hex"));
   await recheckCargoResolverLockV1(snapshot,admission);
   const peerEntry=`name = "${law.peer}"\nversion = "${law.version}"`;
   const differentPeer=initial.replace(peerEntry,`name = "${law.peer}"\nversion = "9.0.0"`);
   expect(differentPeer).not.toBe(initial);
   writeFileSync(live,differentPeer);
   await recheckCargoResolverLockV1(snapshot,admission);
   const changed=differentPeer.replace(`name = "${law.tool}"\nversion = "${law.version}"`,`name = "${law.tool}"\nversion = "9.0.0"`);
   writeFileSync(live,changed);
   await recheckCargoResolverLockV1(snapshot,admission);
  })).rejects.toThrow("Cargo.lock changed in the packages the build depends on");
  expect(existsSync(refusedPath)).toBe(false);
  expect(readdirSync(captureDirectory)).toEqual([]);
 });
},120000);

function provenancePhysical(root:string):CurrentPhysicalOwnerV1{const started=performance.now(),controller=new AbortController();return new CurrentPhysicalOwnerV1(root,{maxBytes:128*1024*1024,maxWork:65536,chunkBytes:1024*1024,cancelled:()=>controller.signal.aborted,remainingMs:()=>60000-(performance.now()-started),onProgress:row=>{}});}

test("internal dep-info authority requires the actual selected source before artifact admission",async()=>{
 const sourceOwnerSchema=(await import("../🧬️schema/📌️source-owner/🔣️.json")).default,validate=new Ajv({strict:true}).compile(sourceOwnerSchema);expect(validate(fixture.internalDepInfoOwnership)).toBe(true);expect(validate({...fixture.internalDepInfoOwnership,foreign:"../foreign.rs"})).toBe(false);
 const vector=fixture.internalDepInfoOwnership,root=mkdtempSync(join(hermeticScratchRootV1("native-build")!,"i-")),buildDirectory=join(root,"build"),manifest=join(root,"Cargo.toml"),selected=join(root,"selected","libunit.rmeta"),receipt=join(root,"receipt.json");writeFileSync(manifest,'[workspace]\n[package]\nname="unit"\nversion="0.0.0"\nedition="2021"\n[lib]\npath='+JSON.stringify(vector.current)+'\n');mkdirSync(dirname(selected));writeFileSync(selected,vector.artifact);for(const file of[vector.current,vector.foreign])writeFileSync(join(root,file),vector.source);
 const expected:string[]=[];for(const name of vector.units){const out=join(buildDirectory,"debug","build",vector.package,name,"out");mkdirSync(out,{recursive:true});const artifact=join(out,"libunit.rmeta"),dep=join(out,"libunit.d"),source=join(root,name==="current"?vector.current:vector.foreign);writeFileSync(artifact,vector.artifact);writeFileSync(dep,`${artifact}: ${source}\n# checksum: structural current source identity witness\n`);if(name==="current")expected.push(dep);}
 const reference=Bun.spawn([registeredToolExecutableV1("cargo"),"metadata","--offline","--no-deps","--format-version=1","--manifest-path",manifest],{cwd:root,stdout:"pipe",stderr:"pipe"}),source=await new Response(reference.stdout).text();expect(await reference.exited).toBe(0);const metadata=JSON.parse(source),target=metadata.packages[0].targets[0].src_path;expect(target).toBe(join(root,vector.current));const independent=vector.units.filter((name:string)=>readFileSync(join(buildDirectory,"debug","build",vector.package,name,"out","libunit.d"),"utf8").split("\n")[0]!.endsWith(": "+target));expect(independent).toEqual(["current"]);
 const original={manifest,cwd:root,command:"check",args:[],buildDirectory,builtAtMs:Date.now(),status:0,cancelled:false,units:[{evidence:{version:1,kind:"discovery",paths:[],producer:null},message:{package_id:"path+file://actual#unit@0.0.0",manifest_path:manifest,target:{name:"unit",kind:["lib"],src_path:target},filenames:[selected]}}],buildScripts:[]};await writeCompletedCargoInvocationProvenanceV1(receipt,original,new Map(),root,()=>provenancePhysical(root));const observation=decodeCargoProvenanceV1(readFileSync(receipt,"utf8"));expect(required(observation.units[0]).depInfo.map(row=>row.path)).toEqual(expected);expect(required(observation.units[0]).inputs.map(row=>row.path)).toEqual([target]);
});

for(const vector of fixture.depInfoBases)test(`compiler dep-info physical owner evidence: ${vector.id}`,async()=>{
 const root=mkdtempSync(join(hermeticScratchRootV1("native-build")!,"d-"));
 for(const name of new Set(["Cargo.toml",vector.manifest,vector.unitManifest])){const path=join(root,name);mkdirSync(dirname(path),{recursive:true});writeFileSync(path,"[workspace]\n");}
 for(const name of vector.files)writeFileSync(join(root,name),"observed source");
 for(const directory of vector.directories??[]){mkdirSync(join(root,directory.path));for(const [name,kind]of directory.entries)if(kind==="directory")mkdirSync(join(root,directory.path,name));else writeFileSync(join(root,directory.path,name),"directory input");}
 const artifact=join(root,"libunit.rmeta"),depInfo=join(root,"unit.d"),receipt=join(root,"receipt.json");writeFileSync(artifact,"observed artifact");writeFileSync(depInfo,`${artifact}: ${vector.source}\n`);
 await writeCompletedCargoInvocationProvenanceV1(receipt,{manifest:join(root,vector.manifest),cwd:root,command:"check",args:[],buildDirectory:null,builtAtMs:Date.now(),status:0,cancelled:false,units:[{evidence:{version:1,kind:"discovery",paths:[],producer:null},message:{manifest_path:join(root,vector.unitManifest),target:{src_path:join(root,vector.target)},filenames:[artifact]}}],buildScripts:[]},new Map(),root,()=>provenancePhysical(root));
 const unit=required(decodeCargoProvenanceV1(readFileSync(receipt,"utf8")).units[0]);expect(required(unit.depInfo[0]).sha256).toBe(createHash("sha256").update(readFileSync(depInfo)).digest("hex"));expect(required(unit.depInfo[0]).sources).toEqual(vector.source.split(" "));expect(required(unit.depInfo[0]).baseDirectory).toBe(vector.base===null?null:join(root,vector.base));
 for(const directory of vector.directories??[]){const input=required(unit.inputs.find(row=>row.path===join(root,directory.path)));expect(input.kind).toBe("directory");expect(input.sha256).toBe(Buffer.from(await crypto.subtle.digest("SHA-256",Buffer.from(JSON.stringify(directory.entries)))).toString("hex"));}
 if(vector.base!==null){expect(required(unit.inputs.find(row=>row.path===join(root,vector.target))).sha256).toBe(createHash("sha256").update(readFileSync(join(root,vector.target))).digest("hex"));expect(fileURLToPath(new URL(vector.anchor??vector.source,pathToFileURL(join(root,vector.base)+"/")))).toBe(join(root,vector.target));}
});

test("compiler dep-info keeps its base when a restored unit names an absent absolute compiler capture",async()=>{
 const root=mkdtempSync(join(hermeticScratchRootV1("native-build")!,"a-")),manifest=join(root,"Cargo.toml"),artifact=join(root,"libunit.rmeta"),depInfo=join(root,"unit.d"),receipt=join(root,"receipt.json"),capture=join(root,"semio-compiler-resources","gone","observation.json");
 writeFileSync(manifest,"[workspace]\n");writeFileSync(join(root,"lib.rs"),"observed source");writeFileSync(artifact,"observed artifact");writeFileSync(depInfo,`${artifact}: lib.rs ${capture}\n`);
 await writeCompletedCargoInvocationProvenanceV1(receipt,{manifest,cwd:root,command:"check",args:[],buildDirectory:null,builtAtMs:Date.now(),status:0,cancelled:false,units:[{evidence:{version:1,kind:"discovery",paths:[],producer:null},message:{manifest_path:manifest,target:{src_path:join(root,"lib.rs")},filenames:[artifact]}}],buildScripts:[]},new Map(),root,()=>provenancePhysical(root));
 const unit=required(decodeCargoProvenanceV1(readFileSync(receipt,"utf8")).units[0]),dep=required(unit.depInfo[0]);expect(dep.baseDirectory).toBe(root);expect(cargoDepInfoResolvedSourcesV1(dep)).toEqual([join(root,"lib.rs"),capture].sort());expect(required(unit.inputs.find(row=>row.path===capture)).kind).toBeNull();
});

test("compiler dep-info of a unit compiled elsewhere names the authored source behind a closed workspace link",async()=>{
 const root=realpathSync(mkdtempSync(join(hermeticScratchRootV1("native-build")!,"m-"))),crate=join(root,"s","unit"),mirror=join(root,".cache","w","0123456789"),alias=join(mirror,"s","unit"),manifest=join(crate,"Cargo.toml"),target=join(crate,"lib.rs"),artifact=join(root,"libunit.rmeta"),receipt=join(root,"receipt.json"),body="observed source";
 for(const directory of [crate,alias])mkdirSync(directory,{recursive:true});writeFileSync(manifest,"[workspace]\n");writeFileSync(target,body);writeFileSync(artifact,"observed artifact");writeFileSync(join(mirror,".semio-mirror.json"),JSON.stringify({schema:"semio.cargo.closed-workspace-mirror/v1",root}));symlinkSync(target,join(alias,"lib.rs"),"file");
 writeFileSync(join(root,"unit.d"),`${artifact}: ${join(alias,"lib.rs")}\n# checksum:blake3=${Buffer.from(blake3(Buffer.from(body))).toString("hex")} file_len:${body.length} ${join(alias,"lib.rs")}\n`);
 await writeCompletedCargoInvocationProvenanceV1(receipt,{manifest,cwd:root,command:"check",args:[],buildDirectory:null,builtAtMs:Date.now(),status:0,cancelled:false,units:[{evidence:{version:1,kind:"discovery",paths:[],producer:null},message:{manifest_path:manifest,target:{src_path:target},filenames:[artifact]}}],buildScripts:[]},new Map(),root,()=>provenancePhysical(root));
 const unit=required(decodeCargoProvenanceV1(readFileSync(receipt,"utf8")).units[0]);
 expect(unit.inputs.map(row=>[row.path,row.sha256])).toEqual([[target,createHash("sha256").update(body).digest("hex")]]);expect(cargoDepInfoResolvedSourcesV1(required(unit.depInfo[0]))).toEqual([target]);
});

const overlongDepInfoV1=async(source:string)=>{
 const root=mkdtempSync(join(hermeticScratchRootV1("native-build")!,"w-")),segments:string[]=[];for(let left=218-root.length;left>0;left-=Math.min(left,100))segments.push("c".repeat(Math.min(left,99)));
 const crate=join(root,...segments),manifest=join(crate,"Cargo.toml"),artifact=join(root,"libunit.rmeta"),depInfo=join(root,"unit.d"),receipt=join(root,"receipt.json"),target=join(crate,"lib.rs");
 mkdirSync(crate,{recursive:true});writeFileSync(join(root,"Cargo.toml"),"[workspace]\n");writeFileSync(manifest,"[workspace]\n");writeFileSync(join(root,"lib.rs"),"observed source");writeFileSync(target,"observed source");writeFileSync(artifact,"observed artifact");
 const relative=segments.join("/")+"/lib.rs";writeFileSync(depInfo,`${artifact}: ${source.replace("$REL",relative)}\n`);
 await writeCompletedCargoInvocationProvenanceV1(receipt,{manifest,cwd:root,command:"check",args:[],buildDirectory:null,builtAtMs:Date.now(),status:0,cancelled:false,units:[{evidence:{version:1,kind:"discovery",paths:[],producer:null},message:{manifest_path:manifest,target:{src_path:target},filenames:[artifact]}}],buildScripts:[]},new Map(),root,()=>provenancePhysical(root));
 return{root,crate,unit:required(decodeCargoProvenanceV1(readFileSync(receipt,"utf8")).units[0])};
};

test("compiler dep-info rejects a crate base whose workspace-root-relative sources join over the path limit",async()=>{
 const{root,crate,unit}=await overlongDepInfoV1("$REL lib.rs");
 expect(resolve(crate,required(unit.depInfo[0]).sources[0]!).length).toBeGreaterThan(256);expect(resolve(root,required(unit.depInfo[0]).sources[0]!).length).toBeLessThanOrEqual(256);
 expect(required(unit.depInfo[0]).baseDirectory).toBe(root);
});

test("compiler dep-info never takes a crate base that re-enters itself through workspace-root-relative sources, whatever the checksum transfer",async()=>{
 const root=mkdtempSync(join(hermeticScratchRootV1("native-build")!,"r-")),crate=join(root,"fw","crate"),link=join(crate,"link"),artifact=join(root,"libunit.rmeta"),depInfo=join(root,"unit.d"),receipt=join(root,"receipt.json"),target=join(crate,"lib.rs"),blake="0".repeat(64);
 mkdirSync(link,{recursive:true});for(const dir of [root,crate])writeFileSync(join(dir,"Cargo.toml"),"[workspace]\n");writeFileSync(target,"observed source");writeFileSync(join(link,"lib.rs"),"observed source");writeFileSync(artifact,"observed artifact");
 writeFileSync(depInfo,`${artifact}: fw/crate/lib.rs fw/crate/link/lib.rs lib.rs\n`+["fw/crate/lib.rs","fw/crate/link/lib.rs","lib.rs"].map(path=>`# checksum:blake3=${blake} file_len:15 ${path}\n`).join(""));
 const physical=provenancePhysical(root),witness={covers:()=>false,canTransfer:()=>true,noteUncheckedInput:()=>{},recheck:async()=>{}} as never,session=new CargoProvenanceSessionV1(sharedProvenanceCustodyV1(root,()=>physical.control),undefined,witness);
 try{
  await session.write(receipt,{manifest:join(crate,"Cargo.toml"),cwd:root,command:"check",args:[],buildDirectory:null,builtAtMs:Date.now(),status:0,cancelled:false,units:[{evidence:{version:1,kind:"discovery",paths:[],producer:null},message:{manifest_path:join(crate,"Cargo.toml"),target:{src_path:target},filenames:[artifact]}}],buildScripts:[]},new Map(),root);
  await session.close();
 }finally{await session.discard();}
 const dep=required(required(decodeCargoProvenanceV1(readFileSync(receipt,"utf8")).units[0]).depInfo[0]);
 expect(dep.baseDirectory).toBe(root);
});

test("compiler dep-info drops the cargo uplift whose absolute sources double the crate directory, whatever the witness",async()=>{
 const root=mkdtempSync(join(hermeticScratchRootV1("native-build")!,"u-")),segments:string[]=[];for(let left=218-root.length;left>0;left-=Math.min(left,100))segments.push("c".repeat(Math.min(left,99)));
 const crate=join(root,...segments),manifest=join(crate,"Cargo.toml"),artifact=join(root,"libunit.rmeta"),receipt=join(root,"receipt.json"),target=join(crate,"lib.rs"),relative=segments.join("/")+"/lib.rs",blake="0".repeat(64);
 mkdirSync(crate,{recursive:true});for(const dir of [root,crate])writeFileSync(join(dir,"Cargo.toml"),"[workspace]\n");writeFileSync(target,"observed source");writeFileSync(artifact,"observed artifact");
 writeFileSync(join(root,"unit.d"),`${artifact}: ${relative}\n# checksum:blake3=${blake} file_len:15 ${relative}\n`);writeFileSync(join(root,"libunit.d"),`${artifact}: ${join(crate,relative)}\n`);
 await writeCompletedCargoInvocationProvenanceV1(receipt,{manifest,cwd:root,command:"check",args:[],buildDirectory:null,builtAtMs:Date.now(),status:0,cancelled:false,units:[{evidence:{version:1,kind:"discovery",paths:[],producer:null},message:{manifest_path:manifest,target:{src_path:target},filenames:[artifact]}}],buildScripts:[]},new Map(),root,()=>provenancePhysical(root));
 const unit=required(decodeCargoProvenanceV1(readFileSync(receipt,"utf8")).units[0]);
 expect(unit.depInfo.map(row=>basename(row.path))).toEqual(["unit.d"]);expect(required(unit.depInfo[0]).baseDirectory).toBe(root);expect(unit.inputs.map(row=>row.path)).toEqual([target]);
});

test("compiler dep-info still refuses an absolute source over the path limit",async()=>{
 await expect(overlongDepInfoV1(`lib.rs ${join(tmpdir(),"z".repeat(300))}`)).rejects.toThrow("exceeds 256 UTF-16 units");
});

for(const vector of fixture.compilerResourceCaptures)test(`compiler resource tracked capture: ${vector.id}`,async()=>{
 const root=mkdtempSync(join(hermeticScratchRootV1("native-build")!,"o-")),buildDirectory=join(root,"compiler"),resourceRoot=join(buildDirectory,"semio-compiler-resources"),capture=join(resourceRoot,"actual","observation.json");mkdirSync(dirname(capture),{recursive:true});
 const producer=join(root,"producer"),caller=join(root,"caller");mkdirSync(producer);mkdirSync(caller);for(const owner of [producer,caller])writeFileSync(join(owner,"Cargo.toml"),"[workspace]\n");
 const producerSource=join(producer,"lib.rs"),callerSource=join(caller,"lib.rs"),input=join(caller,"resource.txt");for(const path of [producerSource,callerSource,input])writeFileSync(path,"observed bytes");
 const observedAtMs=Date.now()-1000,observation={version:1,kind:"compiler-resource",producer:{manifest:join(producer,"Cargo.toml"),source:producerSource},caller:{manifest:join(caller,"Cargo.toml"),crate:"caller",source:callerSource},builtAtMs:observedAtMs,observedAtMs,completed:true,resources:[{kind:"read",path:input,bytes:Buffer.byteLength("observed bytes"),sha256:createHash("sha256").update("observed bytes").digest("hex"),operation:{source:producerSource,line:1,name:"read"},callsite:{source:callerSource,line:1}}]};if(vector.present)writeFileSync(capture,JSON.stringify(observation));
 const messages=[{reason:"compiler-artifact",manifest_path:join(producer,"Cargo.toml"),package_id:"producer",target:{kind:["proc-macro"],name:"producer",src_path:producerSource},filenames:[join(producer,"libproducer.rmeta")]},{reason:"compiler-artifact",manifest_path:join(caller,"Cargo.toml"),package_id:"caller",target:{kind:["lib"],name:"caller",src_path:callerSource},filenames:[join(caller,"libcaller.rmeta")]}];
 for(const message of messages){writeFileSync(message.filenames[0],"actual structural vector artifact");writeFileSync(message.filenames[0].replace(".rmeta",".d"),`${message.filenames[0]}: ${message.target.src_path}${message.target.name==="caller"&&vector.tracked?` ${capture} ${input}`:""}\n`);}
 const receipt=join(root,"receipt.json");await writeCompletedCargoInvocationProvenanceV1(receipt,{manifest:join(caller,"Cargo.toml"),cwd:caller,command:"check",args:[],buildDirectory,builtAtMs:Date.now(),status:0,cancelled:false,units:messages.map(message=>({message,evidence:{version:1,kind:"discovery",paths:[],producer:null}})),buildScripts:[]},new Map(),root,()=>provenancePhysical(root));const captured=decodeCargoProvenanceV1(readFileSync(receipt,"utf8")).compilerResources;expect(captured.length).toBe(vector.count);
 if(vector.count){const record=captured[0];expect(record.path).toBe(capture);if(vector.present){expect(record.sha256).toBe(createHash("sha256").update(readFileSync(capture)).digest("hex"));expect(Object.hasOwn(record,"text")).toBe(false);expect(JSON.parse(readFileSync(capture,"utf8")).observedAtMs).toBe(observedAtMs);expect(record.producerUnit).toEqual(messages[0]);expect(record.callerUnit).toEqual(messages[1]);const digest=Buffer.from(await crypto.subtle.digest("SHA-256",readFileSync(input))).toString("hex");expect(record.resources[0].sha256).toBe(digest);expect(record.resources[0].input.sha256).toBe(digest);expect(record.resources[0].bytes).toBe(Buffer.byteLength("observed bytes"));expect(record.resources[0].sourceExact).toBe(true);expect(Object.hasOwn(record.resources[0],"outputSha256")).toBe(false);expect(readdirSync(dirname(capture))).toEqual(["observation.json"]);}else{expect(record.sha256).toBeNull();expect(record.callerUnit).toBeNull();expect(record.producerUnit).toBeNull();}}
});

for(const vector of fixture.resourceReads)test(`in-place resource read authority: ${vector.id}`,async()=>{
 const root=mkdtempSync(join(hermeticScratchRootV1("native-build")!,"r-")),input=join(root,"i"),out=join(root,"o"),receipt=join(root,"r.json");mkdirSync(out);
 const consumed=Buffer.from(vector.hex,"hex"),current=Buffer.from(vector.currentHex,"hex"),digest=Buffer.from(await crypto.subtle.digest("SHA-256",consumed)).toString("hex");
 writeFileSync(input,current);const observation={kind:"read",path:input,bytes:consumed.length,sha256:digest,operation:{source:input,line:1,name:"read"}};
 const validate=new Ajv({strict:true}).compile(resourceReadSchema);expect(validate(observation)).toBe(true);expect(validate({...observation,output:join(out,"copy.bin")})).toBe(false);
 writeFileSync(join(out,"semio-runtime-resource-inputs.jsonl"),JSON.stringify(observation)+"\n");
 await writeCompletedCargoInvocationProvenanceV1(receipt,{manifest:join(root,"Cargo.toml"),cwd:root,command:"check",args:[],buildDirectory:null,builtAtMs:Date.now(),status:0,cancelled:false,units:[],buildScripts:[{package_id:"actual",out_dir:out}]},new Map(),root,()=>provenancePhysical(root));
 const row=decodeCargoProvenanceV1(readFileSync(receipt,"utf8")).buildResources[0].resources[0];expect(row.input).toEqual(observation);expect(row.bytes).toBe(current.length);expect(row.sha256).toBe(createHash("sha256").update(current).digest("hex"));expect(row.sourceExact).toBe(vector.exact);expect(Object.hasOwn(row,"outputSha256")).toBe(false);expect(readdirSync(out)).toEqual(["semio-runtime-resource-inputs.jsonl"]);
});

test("actual compiler resource read consumes in-place bytes and tracks only original authority",async()=>{
 const root=mkdtempSync(join(hermeticScratchRootV1("native-build")!,"h-")),input=join(root,"i"),capture=join(root,"c"),source=join(root,"m.rs"),binary=join(root,process.platform==="win32"?"m.exe":"m");
 const compilerOwner=fileURLToPath(new URL("../📥️resources/🧮️compiler/🦀️.rs",import.meta.url)),hashOwner=fileURLToPath(new URL("../../../../🔏️hash/🦀️.rs",import.meta.url));writeFileSync(input,Buffer.from("00ff0180","hex"));
 const program=`extern crate self as semio_framework_hash;#[path=${JSON.stringify(hashOwner)}]mod hash_owner;pub use hash_owner::sha256_hex;#[path=${JSON.stringify(compilerOwner)}]mod compiler_owner;fn track(path:&std::path::Path){println!("TRACK:{}",path.display());}fn main(){let args:Vec<String>=std::env::args().collect();let path=std::path::PathBuf::from(&args[1]);let bytes=compiler_owner::with_compiler_resources_v1(&args[5],".",Some(path.clone()),Some(args[2].clone()),track,||compiler_owner::read(&path).unwrap());assert_eq!(bytes,vec![0,255,1,128]);println!("DIGEST:{}",sha256_hex(&bytes));}`;
 writeFileSync(source,program);const built=spawnSync("rustc",["--edition=2024",source,"-o",binary],{cwd:root,encoding:"utf8",timeout:60000});expect(built.status,built.stderr+String(built.error??"")).toBe(0);
 const ran=spawnSync(binary,[input,capture,"unused",root,compilerOwner],{cwd:root,encoding:"utf8",timeout:10000,env:{...process.env,CARGO_MANIFEST_DIR:root,CARGO_CRATE_NAME:"harness",SEMIO_COMPILER_RESOURCE_ROOT:capture}});expect(ran.status).toBe(0);
 const captures=readdirSync(capture);expect(captures.length).toBe(1);const observationPath=join(capture,captures[0],"observation.json"),observation=JSON.parse(readFileSync(observationPath,"utf8")),row=observation.resources[0];expect(readdirSync(join(capture,captures[0]))).toEqual(["observation.json"]);
 const digest=Buffer.from(await crypto.subtle.digest("SHA-256",readFileSync(input))).toString("hex");expect(row.path).toBe(input);expect(row.bytes).toBe(4);expect(row.sha256).toBe(digest);expect(new Ajv({strict:true}).compile(resourceReadSchema)(row)).toBe(true);expect(row.operation.source).toBe(compilerOwner);expect(row.callsite.source).toBe(source);
 expect(ran.stdout.trim().split("\n")).toEqual(["TRACK:"+input,"TRACK:"+observationPath,"DIGEST:"+digest]);expect(observation.completed).toBe(true);
 mkdirSync(join(root,"x"));
 for(const name of ["m.rs","/semio/workspace/m.rs"]){
  const other=join(root,"c-"+(name.startsWith("/")?"v":"r"));mkdirSync(other);
  const again=spawnSync(binary,[input,other,"unused",root,name],{cwd:join(root,"x"),encoding:"utf8",timeout:10000,env:{...process.env,CARGO_MANIFEST_DIR:join(root,"x"),CARGO_CRATE_NAME:"harness",SEMIO_COMPILER_RESOURCE_ROOT:other}});expect(again.status).toBe(0);
  const moved=JSON.parse(readFileSync(join(other,readdirSync(other)[0]!,"observation.json"),"utf8"));expect(moved.producer).toEqual({manifest:join(root,"Cargo.toml"),source:source});
 }
});


test("completed compiler unit custody requires explicit discovery or received candidate authority",async()=>{
 const schema=(await import("../🧬️schema/🧾️unit-evidence/🔣️.json")).default,validate=new Ajv({strict:true}).compile(schema);for(const vector of[fixture.unitEvidence.discovery,fixture.unitEvidence.received]){expect(validate(vector)).toBe(true);for(const key of fixture.unitEvidence.required){const invalid={...vector};delete invalid[key];expect(validate(invalid)).toBe(false);}}
 const root=mkdtempSync(join(directFixtureOutput(),"u-")),manifest=join(root,"Cargo.toml"),source=join(root,"unit.rs"),artifact=join(root,"libunit.rmeta"),receipt=join(root,"receipt.json");writeFileSync(manifest,'[workspace]\n[package]\nname="unit"\nversion="0.0.0"\nedition="2021"\n[lib]\npath="unit.rs"\n');writeFileSync(source,"pub fn unit() {}\n");writeFileSync(artifact,fixture.internalDepInfoOwnership.artifact);const reference=Bun.spawn([registeredToolExecutableV1("cargo"),"metadata","--offline","--no-deps","--format-version=1","--manifest-path",manifest],{cwd:root,stdout:"pipe",stderr:"pipe"}),metadata=JSON.parse(await new Response(reference.stdout).text());expect(await reference.exited).toBe(0);expect(metadata.packages[0].targets[0].src_path).toBe(source);const invocation={manifest,cwd:root,command:"check",args:[],buildDirectory:null,builtAtMs:Date.now(),status:0,cancelled:false,units:[{message:{package_id:"path+file://actual#unit@0.0.0",manifest_path:manifest,target:{name:"unit",kind:["lib"],src_path:source},filenames:[artifact]}}],buildScripts:[]};await expect(writeCompletedCargoInvocationProvenanceV1(receipt,invocation,new Map(),root,()=>provenancePhysical(root))).rejects.toThrow();expect(existsSync(receipt)).toBe(false);
});

test("a build with declared deliverables stages exactly those files and none of the sibling library outputs", async () => { const stop = new AbortController(); await withBuildStorageV1(stop.signal, async (held, admission) => {
  const spec = fixture.deliverables, root = mkdtempSync(join(held.root, "d-")), source = join(root, "owner"), emitted = join(root, "emitted");
  mkdirSync(source); mkdirSync(emitted);
  const manifest = join(source, "Cargo.toml"), sourcePath = join(source, "lib.rs");
  writeFileSync(manifest, '[workspace]\n[package]\nname="fixture"\nversion="0.1.0"\nedition="2021"\n[lib]\npath="lib.rs"\ncrate-type=["cdylib","rlib"]\n'); writeFileSync(join(source, "Cargo.lock"), 'version=4\n[[package]]\nname="fixture"\nversion="0.1.0"\n'); writeFileSync(sourcePath, "");
  writeFileSync(join(emitted, spec.component), Buffer.from(spec.wasmHex, "hex")); writeFileSync(join(emitted, spec.library), spec.libraryText);
  const message = { reason: "compiler-artifact", manifest_path: manifest, package_id: `path+${pathToFileURL(source).href}#fixture@0.1.0`, target: { kind: ["cdylib", "rlib"], name: "fixture", src_path: sourcePath }, filenames: [join(emitted, spec.library), join(emitted, spec.component)] };
  const policy = { version: 1 as const, mode: "prototype" as const, compilerConfiguration: lawCompilerConfigurationV1(root), cwd: source, buildDirectory: join(root, "compiler"), leaseDirectory: fixtureLeaseDirectory, captureDirectory: join(root, "captures"), budgetMs: 120000 };
  const depInfo = join(emitted, spec.component.replace(/\.wasm$/u, "") + ".d"), depText = `${join(emitted, spec.component)}: ${sourcePath}\n`;
  let observed: string[] = [];
  await buildCargoArtifacts(manifest, ["--lib"], policy, lawBuildOptionsV1(held, admission, { deliverables: [spec.extension], output: "dist/components/prototype", validate: (files) => { observed = [...files.keys()]; }, commandPort: {compilerIdentity:"fixture-compiler-v1",toolchainIdentity:"fixture-toolchain-v1", command: process.execPath, args: ["-e", `require("node:fs").writeFileSync(${JSON.stringify(depInfo)},${JSON.stringify(depText)});process.stdout.write(${JSON.stringify(JSON.stringify(message) + "\n")})`] } }));
  expect(observed).toEqual([spec.component]);
  expect(readdirSync(join(source, "dist/components/prototype")).filter((name) => !name.startsWith("."))).toEqual([spec.component]);
}); });

test("compiler failures retain the original diagnostic even when source churn triggers a retry", () => {
  for (const row of fixture.compilerFailureReasons) {
    for (const live of [0, 10]) {
      const diagnostics = new BoundedDiagnosticsV1(null, () => {}, live, 1);
      for (const line of row.lines) diagnostics.line(line);
      expect(diagnostics.failureReason ?? null).toEqual(row.expected);
    }
  }
});

test("compiler diagnostics stay inside their line budget while the complete stream and the newest failure lines survive", () => {
  const spec = fixture.diagnostics, directory = mkdtempSync(join(directFixtureOutput(), "g-")), path = join(directory, "cargo.log");
  const shown: string[] = [], fd = openSync(path, "w"), rows = Array.from({ length: spec.lines }, (_, index) => `line ${index}`);
  const diagnostics = new BoundedDiagnosticsV1(fd, (line) => shown.push(line), spec.live, spec.newest);
  for (const row of rows) diagnostics.line(row);
  closeSync(fd);
  expect(shown).toEqual(rows.slice(0, spec.live));
  expect(diagnostics.suppressed).toBe(spec.lines - spec.live);
  expect(readFileSync(path, "utf8").split("\n").slice(0, spec.lines)).toEqual(rows);
  const chosen = process.env.SEMIO_LANGUAGE; process.env.SEMIO_LANGUAGE = "en";
  try { expect(diagnostics.finish(false, path)).toEqual([`[cargo] ${spec.lines - spec.live} diagnostic line(s) not shown; complete log: ${path}`]); expect(diagnostics.finish(true, path).slice(1)).toEqual(rows.slice(-spec.newest)); } finally { if (chosen === undefined) delete process.env.SEMIO_LANGUAGE; else process.env.SEMIO_LANGUAGE = chosen; }
  expect(new BoundedDiagnosticsV1(null, () => {}, spec.live, spec.newest).finish(true, null)).toEqual([]);
});

test("a failing diagnostics log write never aborts the diagnostics stream a compiler build drains", () => {
  const spec = fixture.diagnostics, shown: string[] = [], fd = openSync(join(mkdtempSync(join(directFixtureOutput(), "g-")), "cargo.log"), "w");
  closeSync(fd);
  const diagnostics = new BoundedDiagnosticsV1(fd, (line) => shown.push(line), spec.live, spec.newest);
  const rows = Array.from({ length: spec.lines }, (_, index) => `line ${index}`);
  expect(() => rows.forEach((row) => diagnostics.line(row))).not.toThrow();
  expect(shown).toEqual(rows.slice(0, spec.live));
  expect(diagnostics.suppressed).toBe(spec.lines - spec.live);
});

/** 🎛️ Owns this fixture compiler phase with its actual signal and fixed test deadline. */
/** 🗄️ Runs one fixture build inside an original compiler reservation derived from a fresh issued invocation and the test's own cancellation. */
function withBuildStorageV1<T>(signal:AbortSignal,body:(held:LawStorageV1,control:CompilerAdmissionControl,invocation:ScriptInvocation)=>Promise<T>):Promise<T>{return relayInvocation(original=>withIssuedLawStorageV1(original,signal,body));}

registerIsolatedBuildTestV1(import.meta.path, "capture provenance consumes the original remainder after deliverable validation", {bodyMilliseconds:120000,scope:{kind:"body"}}, async (checkpoint) => { const controller = new AbortController(); await withBuildStorageV1(controller.signal, async (held, admission) => {
  const law = fixture.captureProvenanceDeadline, spec = fixture.deliverables, root = mkdtempSync(join(held.root, "e-")), source = join(root, "owner"), artifact = join(root, spec.component), manifest = join(source, "Cargo.toml");
  mkdirSync(source);
  writeFileSync(manifest, '[workspace]\n[package]\nname="fixture"\nversion="0.1.0"\nedition="2021"\n[lib]\npath="lib.rs"\ncrate-type=["cdylib"]\n'); writeFileSync(join(source, "Cargo.lock"), 'version=4\n[[package]]\nname="fixture"\nversion="0.1.0"\n');
  writeFileSync(join(source, "lib.rs"), "");
  writeFileSync(artifact, Buffer.from(spec.wasmHex, "hex"));
  const message = { reason: "compiler-artifact", manifest_path: manifest, package_id: `path+${pathToFileURL(source).href}#fixture@0.1.0`, target: { kind: ["cdylib"], name: "fixture", src_path: join(source, "lib.rs") }, filenames: [artifact] };
  const depInfo = artifact.replace(/\.wasm$/u, "") + ".d", depText = `${artifact}: ${join(source, "lib.rs")}\n`;
  expect(new Ajv({ strict: true }).compile({ type: "number", maximum: 0 })(law.remainingAfterValidation)).toBe(true);
  const realNow = performance.now.bind(performance); let skew = 0, receipt: string | undefined; const clock = spyOn(performance, "now").mockImplementation(() => realNow() + skew);
  try { await expect(buildCargoArtifacts(manifest, ["--lib"], { version: 1, mode: "prototype", compilerConfiguration: lawCompilerConfigurationV1(root), cwd: source, buildDirectory: join(root, "b"), leaseDirectory: fixtureLeaseDirectory, captureDirectory: join(root, "c"), budgetMs: 120000 }, lawBuildOptionsV1(held, admission, { deliverables: [spec.extension], output: "dist/components/prototype", validate: () => { skew += 1_000_000_000; }, provenance: path => { receipt = path; }, commandPort: {compilerIdentity:"fixture-compiler-v1",toolchainIdentity:"fixture-toolchain-v1", command: process.execPath, args: ["-e", `require("node:fs").writeFileSync(${JSON.stringify(depInfo)},${JSON.stringify(depText)});process.stdout.write(${JSON.stringify(JSON.stringify(message) + "\n")})`] } }))).rejects.toMatchObject({name:"ProgressDeadlineExpired",reason:law.expectedReason}); } finally { clock.mockRestore(); }
  expect(receipt !== undefined).toBe(law.expectedPublished);
  expect(existsSync(join(source, "dist/components/prototype", spec.component))).toBe(false);
  expect(controller.signal.aborted).toBe(law.expectedSignalAborted);checkpoint();
}); }, new RegExp(fixture.captureProvenanceDeadline.expectedError, "u"));

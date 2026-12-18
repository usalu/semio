import {registeredToolExecutableV1} from "../../../../../../../../🔨️modules/🏃️process/🧰️tools/🏃️run/🟦️.ts";
import {repositoryCargoPreparationStorageV1} from "../../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🛠️preparation/🟦️.ts";
import {test,expect} from "bun:test";
import assert from "node:assert/strict";
import Ajv from "ajv";
import {mkdirSync,writeFileSync,readFileSync,readdirSync} from "node:fs";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
import schema from "../🧬️schema/🔣️.json";
import fixture from "./🧫️fixtures/🔣️.json";
import policy from "../../🎛️control/🚪️cli/🧩️entrypoint/🧪️tests/🧫️fixtures/🔣️.json";
import {CargoCommandEntryOwnerV1} from "../../🎛️control/🚪️cli/🧩️entrypoint/🟦️.ts";
import {parseCargoCommandRequestV1,runCargoCommandV1} from "../🟦️.ts";
import {decodeCargoProvenanceV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🧾️receipt/🟦️.ts";
import{privateRepositoryWorkspaceV1}from"../../../../🧪️testing/🧫️private-repository/🟦️.ts";
const repository=await privateRepositoryWorkspaceV1();

test("actual Cargo command request requires explicit root argv environment and storage",()=>{
 const validate=new Ajv({strict:true}).compile(schema);expect(validate(fixture.request)).toBe(true);assert.deepEqual(parseCargoCommandRequestV1(fixture.request),fixture.request);for(const key of fixture.missing){const value:Record<string,unknown>={...fixture.request};delete value[key];expect(validate(value)).toBe(false);expect(()=>parseCargoCommandRequestV1(value)).toThrow();}for(const row of fixture.bad){const key=row[0],bad=row[1];assert.ok(typeof key==="string");const value={...fixture.request,[key]:bad};expect(validate(value)).toBe(false);expect(()=>parseCargoCommandRequestV1(value)).toThrow();}
});
test("actual Cargo command uses its required owner through real native execution and retirement",async()=>{
 const output=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!output)throw Error("Original caller-owned artifacts required");const cwd=join(output,"owner");mkdirSync(cwd,{recursive:true});const environment=Object.fromEntries(Object.entries(process.env).filter((row):row is [string,string]=>typeof row[1]==="string"));delete environment.SEMIO_TEST_ARTIFACT_DIR;const request={version:1 as const,root:cwd,cwd,args:["--version"],environment,storage:{version:1 as const,directory:output,leaseDirectory:repositoryCargoPreparationStorageV1(repository.root).leaseDirectory,program:repositoryCargoPreparationStorageV1(repository.root).program},provenance:{version:1 as const,buildDirectory:join(cwd,"compiler"),targetDirectory:join(cwd,"target"),mirrorDirectory:null}},events:string[]=[],owner=new CargoCommandEntryOwnerV1({...policy.policy,maximumElapsedMilliseconds:10000},line=>events.push(line));await runCargoCommandV1(request,owner);expect(owner.cli.workspace.state).toBe("retired");expect(events.length).toBeGreaterThan(0);const reference=Bun.spawn([registeredToolExecutableV1("cargo"),"--version"],{cwd,env:environment,stdout:"pipe",stderr:"pipe"});expect(await reference.exited).toBe(0);expect(await new Response(reference.stdout).text()).toMatch(/^cargo /u);
});
test("actual Cargo command refuses cancelled owning authority before native publication",async()=>{
 const output=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!output)throw Error("Original caller-owned artifacts required");const events:string[]=[],owner=new CargoCommandEntryOwnerV1(policy.policy,line=>events.push(line));owner.cli.cancelDiscovery();await expect(runCargoCommandV1({version:1,root:process.cwd(),cwd:process.cwd(),args:["--version"],environment:{},storage:{version:1,directory:output,leaseDirectory:repositoryCargoPreparationStorageV1(repository.root).leaseDirectory,program:repositoryCargoPreparationStorageV1(repository.root).program},provenance:{version:1,buildDirectory:join(output,"compiler"),targetDirectory:join(output,"target"),mirrorDirectory:null}},owner)).rejects.toThrow();expect(owner.cli.workspace.state).toBe("retired");
});

test("actual Cargo command retains complete native compiler input and feature custody",async()=>{
 const output=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!output)throw Error("Original caller-owned artifacts required");const root=join(output,"native"),buildDirectory=join(output,"compiler");mkdirSync(root,{recursive:true});writeFileSync(join(root,"Cargo.toml"),fixture.native.manifest);writeFileSync(join(root,"Cargo.lock"),fixture.native.lock);writeFileSync(join(root,"lib.rs"),fixture.native.source);
 const environment=Object.fromEntries(Object.entries(process.env).filter((row):row is [string,string]=>typeof row[1]==="string"));delete environment.SEMIO_TEST_ARTIFACT_DIR;environment.CARGO_TARGET_DIR=join(output,"target");const args=["check","--manifest-path",join(root,"Cargo.toml"),"--locked","--offline","--features","owned","--message-format=json"],events:string[]=[],owner=new CargoCommandEntryOwnerV1({...policy.policy,maximumElapsedMilliseconds:30000},line=>events.push(line));await runCargoCommandV1({version:1,root,cwd:root,args,environment,storage:{version:1,directory:output,leaseDirectory:repositoryCargoPreparationStorageV1(repository.root).leaseDirectory,program:repositoryCargoPreparationStorageV1(repository.root).program},provenance:{version:1,buildDirectory,targetDirectory:join(output,"target"),mirrorDirectory:null}},owner);
 const ledger=join(buildDirectory,"semio-cargo-provenance"),names=readdirSync(ledger);expect(names).toHaveLength(1);const observation=decodeCargoProvenanceV1(readFileSync(join(ledger,names[0]!),"utf8"));expect(observation.args).toEqual(args);expect(observation.cwd).toBe(root);expect(observation.manifest).toBe(join(root,"Cargo.toml"));expect(observation.status).toBe(0);expect(observation.cancelled).toBe(false);expect(owner.cli.workspace.state).toBe("retired");expect(events.length).toBeGreaterThan(0);const unit=observation.units.find(row=>{const target=row.message.target;assert.ok(target!==null&&typeof target==="object");return "name" in target&&target.name===fixture.native.name;});assert.ok(unit);expect(unit.message.features).toEqual(["owned"]);expect(unit.depInfo.length).toBeGreaterThan(0);expect(unit.inputs.some(row=>row.path===join(root,"lib.rs")&&row.kind==="file"&&typeof row.sha256==="string")).toBe(true);expect(unit.artifacts.every(row=>typeof row.sha256==="string")).toBe(true);
 const reference=Bun.spawn([registeredToolExecutableV1("cargo"),"metadata","--manifest-path",join(root,"Cargo.toml"),"--locked","--offline","--no-deps","--format-version=1"],{cwd:root,env:environment,stdout:"pipe",stderr:"pipe"});const text=await new Response(reference.stdout).text();expect(await reference.exited).toBe(0);const independent=JSON.parse(text);const target=unit.message.target;assert.ok(target!==null&&typeof target==="object"&&"src_path" in target);expect(independent.packages[0].targets[0].src_path).toBe(target.src_path);expect(independent.packages[0].manifest_path).toBe(unit.message.manifest_path);
});

test("actual Cargo command runs a selected package against the closed workspace of its closure, with a broken member and a missing member beside it, and reports checkout paths only",async()=>{
 const output=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!output)throw Error("Original caller-owned artifacts required");
 const root=join(output,"🧬closed-root");mkdirSync(join(root,"crates/app/src"),{recursive:true});mkdirSync(join(root,"crates/lib/src"),{recursive:true});mkdirSync(join(root,"crates/broken/src"),{recursive:true});
 const pkg=(name:string,dependencies="")=>`[package]\nname="${name}"\nversion="0.1.0"\nedition="2021"\n[dependencies]\n${dependencies}\n`;
 writeFileSync(join(root,"Cargo.toml"),`[workspace]\nresolver="2"\nmembers=["crates/*"]\n`);
 writeFileSync(join(root,"crates/app/Cargo.toml"),pkg("app",'lib={path="../lib"}'));writeFileSync(join(root,"crates/app/src/lib.rs"),"pub fn f()->u8{lib::f()}\n");
 writeFileSync(join(root,"crates/lib/Cargo.toml"),pkg("lib"));writeFileSync(join(root,"crates/lib/src/lib.rs"),"pub fn f()->u8{1}\n");
 writeFileSync(join(root,"crates/broken/Cargo.toml"),pkg("broken"));writeFileSync(join(root,"crates/broken/src/lib.rs"),"");
 const environment=Object.fromEntries(Object.entries(process.env).filter((row):row is [string,string]=>typeof row[1]==="string"));delete environment.SEMIO_TEST_ARTIFACT_DIR;
 const locked=Bun.spawnSync([registeredToolExecutableV1("cargo"),"generate-lockfile","--offline"],{cwd:root,env:environment});expect(locked.exitCode).toBe(0);
 writeFileSync(join(root,"crates/broken/Cargo.toml"),"this is = not [toml\n");writeFileSync(join(root,"Cargo.toml"),`[workspace]\nresolver="2"\nmembers=["crates/*","missing/member"]\n`);
 const request=(args:string[])=>({version:1 as const,root,cwd:root,args,environment,storage:{version:1 as const,directory:output,leaseDirectory:repositoryCargoPreparationStorageV1(repository.root).leaseDirectory,program:repositoryCargoPreparationStorageV1(repository.root).program},provenance:{version:1 as const,buildDirectory:join(root,"compiler"),targetDirectory:join(root,"target"),mirrorDirectory:join(output,"closed-provenance")}});
 const events:string[]=[],owner=new CargoCommandEntryOwnerV1({...policy.policy,maximumElapsedMilliseconds:60000},line=>events.push(line)),written:string[]=[],original=process.stdout.write.bind(process.stdout),notices:string[]=[],errors=process.stderr.write.bind(process.stderr);
 (process.stdout as any).write=(chunk:any,callback?:any)=>{written.push(String(chunk));return original(chunk,callback);};(process.stderr as any).write=(chunk:any,callback?:any)=>{notices.push(String(chunk));return errors(chunk,callback);};
 try{await runCargoCommandV1(request(["check","--message-format=json","--offline","-p","app","--manifest-path",join(root,"crates/app/Cargo.toml")]),owner);}finally{(process.stdout as any).write=original;(process.stderr as any).write=errors;}
 expect(owner.cli.workspace.state).toBe("retired");
 const messages=written.join("").split("\n").filter(line=>line.startsWith("{")).map(line=>JSON.parse(line)).filter(message=>message.reason==="compiler-artifact");
 expect(messages.map((message:any)=>message.target.name).sort()).toEqual(["app","lib"]);
 for(const message of messages){expect(message.manifest_path.startsWith(root+"/crates/")).toBe(true);expect(message.package_id).toContain(pathToFileURL(root).pathname+"/crates/");expect(JSON.stringify(message)).not.toContain("/.cache/w/");}
 expect(notices.join("")).toMatch(/closed workspace of 2 crate\(s\).*geschlossenen Workspace aus 2 Crate/su);
 const receipts=readdirSync(join(output,"closed-provenance"));expect(receipts.length).toBeGreaterThan(0);
 for(const name of receipts)expect(readFileSync(join(output,"closed-provenance",name),"utf8")).not.toContain("/.cache/w/");
 const whole=Bun.spawnSync([registeredToolExecutableV1("cargo"),"check","--offline","--manifest-path",join(root,"crates/app/Cargo.toml")],{cwd:root,env:{...environment,CARGO_TARGET_DIR:join(output,"closed-whole")}});
 expect(whole.exitCode).not.toBe(0);
});

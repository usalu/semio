import{capturedLoaderPrefixV1}from"../../../../🏗️build/📥️source/🔏️closure/🍞️bun/🚚️launch/🟨️.mjs";
import {test,expect} from "bun:test";
import {createHash} from "node:crypto";
import {Database} from "bun:sqlite";
import {mkdtempSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {manifestOfFilesV1} from "../../../../🏗️build/📥️source/🔏️closure/🧪️tests/🗃️contents/🟦️.ts";
import {capturedBunWorkerEnvelopeV1} from "../🟦️.ts";

test("captured Bun worker requires exact adopted source bytes",()=>{
 const text='{"version":1,"fixture":"worker"}',sha=createHash("sha256").update(text).digest("hex"),db=new Database(":memory:");
 try{
  const owner={command:process.execPath,arguments:["--eval","loader","--",sha],environment:{BUN_RUNTIME_TRANSPILER_CACHE_PATH:"0"},implementation:sha,text:()=>text};
  const launch=capturedBunWorkerEnvelopeV1(owner);expect(launch.command).toBe(process.execPath);expect(launch.arguments.at(-1)).toBe("--semio-retained-actor-worker");expect(launch.auxiliaryInput.text).toBe(text);expect(db.query("select length(?1)=64 and ?1=?2 as valid").get(sha,owner.implementation)).toEqual({valid:1});
  expect(()=>capturedBunWorkerEnvelopeV1(undefined)).toThrow();expect(()=>capturedBunWorkerEnvelopeV1({...owner,text:()=>text+"x"})).toThrow();expect(()=>capturedBunWorkerEnvelopeV1({...owner,command:"other"})).toThrow();
 }finally{db.close();}
});

test("forged captured worker proof refuses before request input",async()=>{const {runScriptProgram}=await import("../../🟦️bun/🟦️.ts");await expect(runScriptProgram({} as never)).rejects.toThrow(/command-entry-authentication-required/);});

test("captured loader receives its image and request on separate owned channels",async()=>{
 const {resolve,join}=await import("node:path"),library=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"),routing=await import("@semio-tech/process/routing"),{runOwnedCommand}=await import("@semio-tech/process/execution"),{buildSourceClosureStreamLoaderV1}=await import(join(library,"🏗️build/📥️source/🔏️closure/🟦️.ts")),{createNativeBuildCallerCapabilitiesV1}=await import(join(library,"🏗️build/📥️caller/🟦️.ts")),root=process.cwd(),entry="export async function runCapturedBuildSourceV1(args){let s=\"\";for await(const c of process.stdin)s+=c;console.log(JSON.stringify({args,input:s}))}",sha=(value:string)=>createHash("sha256").update(value).digest("hex"),made=manifestOfFilesV1(mkdtempSync(join(tmpdir(),"worker-")),root,"fixture.ts",{"fixture.ts":entry}),text=made.text,caps=createNativeBuildCallerCapabilitiesV1(root,["run","fixture:captured-worker"],"nx",{SEMIO_BUILD_MODE:"release"});let output="";
 await routing.withScriptProcessEnvelope(routing.createScriptProcessEnvelope({version:1,owner:"test:captured-worker",maximumElapsedMilliseconds:10000},caps,Date.now()),async invocation=>{const control=routing.createIssuedResourceControlV1(invocation,"test:worker",10000);await runOwnedCommand(process.execPath,[...capturedLoaderPrefixV1(buildSourceClosureStreamLoaderV1),sha(text),"--fixture-role"],root,"captured-worker-fixture",0,{control,signal:control.signal,input:"request-body",auxiliaryInput:{version:1,text},stdout:"ignore",output:{maximumBytes:4096,maximumLines:10},outputConsumer:(bytes,channel)=>{if(channel==="stdout")output+=Buffer.from(bytes).toString("utf8");},env:{...process.env,...made.environment,BUN_RUNTIME_TRANSPILER_CACHE_PATH:"0"}});});
 expect(JSON.parse(output)).toEqual({args:["--fixture-role"],input:"request-body"});
});

test("sealed loader resolves only declared installed package identities",async()=>{
 const {buildSourceClosureStdinLoaderV1}=await import("../../../../🏗️build/📥️source/🔏️closure/🟦️.ts"),{createRequire}=await import("node:module"),{dirname,join}=await import("node:path"),fs=await import("node:fs"),require=createRequire(import.meta.url),physical=require.resolve("typescript"),version=JSON.parse(fs.readFileSync(join(dirname(physical),"../package.json"),"utf8")).version,source="import {createRequire} from \"node:module\"; import {fileURLToPath} from \"node:url\"; export async function runCapturedBuildSourceV1(){console.log(createRequire(fileURLToPath(import.meta.url)).resolveAdmitted(\"typescript\"))}",hash=(v:string)=>createHash("sha256").update(v).digest("hex");
 const run=(target:string|undefined)=>{const imports=target?{typescript:target}:{},made=manifestOfFilesV1(mkdtempSync(join(tmpdir(),"worker-")),process.cwd(),"fixture.ts",{"fixture.ts":source},()=>imports),text=made.text,p=Bun.spawnSync({cmd:[process.execPath,...capturedLoaderPrefixV1(buildSourceClosureStdinLoaderV1),hash(text)],stdin:Buffer.from(text),stdout:"pipe",stderr:"pipe",env:{...process.env,...made.environment}});return {status:p.exitCode,out:p.stdout.toString().trim(),err:p.stderr.toString()};};
 const actual=run("installed:typescript@"+version);expect(actual.status).toBe(0);expect(actual.out).toBe(physical);const undeclared=run(undefined);expect(undeclared.status).not.toBe(0);const stale=run("installed:typescript@0.0.0");expect(stale.status).not.toBe(0);expect(stale.err).toContain("installed");
});

test("actor package paths use the admitted resolver",async()=>{const {readFileSync}=await import("node:fs"),{resolve}=await import("node:path"),source=readFileSync(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📜️script.ts"),"utf8");for(const name of ["@bytecodealliance/jco/component","@bytecodealliance/jco-transpile/component","@bytecodealliance/preview2-shim/io","typescript"])expect(source).toContain("browserActorRequireV1.resolve(\""+name+"\")");expect(source).not.toContain("import.meta.resolve(");const {closureLiteralSitesV1}=await import("../../../🚀️bootstrap/🛠️tools/🔏️authorizers/🧭️sites/🟦️.ts"),sites=closureLiteralSitesV1("actor.ts",source);for(const name of ["@bytecodealliance/jco/component","@bytecodealliance/jco-transpile/component","@bytecodealliance/preview2-shim/io","typescript"])expect(sites.some(site=>site.specifier===name)).toBe(true);});

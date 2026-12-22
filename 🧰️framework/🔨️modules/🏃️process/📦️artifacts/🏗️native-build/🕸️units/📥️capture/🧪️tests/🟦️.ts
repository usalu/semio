import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Command} from "commander";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {cargoPlanningOutputBytesV1,captureCargoCompilationGraphV1,projectCargoCompilerPlanningArgumentsV1,cargoOwnedLockStaleEditV1,type CargoCompilerPlanningPortV1} from "../🟦️.ts";
import {registerCargoLockEnsurerV1} from "../../../../../🦀️cargo-workspace/🟦️.ts";
import schema from "../🧬️schema/📋️projection.json" with {type:"json"};
import policy from "../🔣️policy.json" with {type:"json"};
import {concurrentEditOfV1,retryOnConcurrentEditV1} from "../../../../../../📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import {cargoLockStaleFailureV1} from "../../../../../🦀️cargo-workspace/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};
test("Cargo run compiler projection preserves exact selectors and excludes runtime arguments",()=>{
 expect(new Ajv({strict:true}).validate(schema,policy)).toBe(true);
 for(const row of fixture.cases){const original=[...row.arguments],observed=projectCargoCompilerPlanningArgumentsV1(original,fixture.facts);expect(observed,row.name).toEqual(row.expected);expect(original).toEqual(row.arguments);if(original[0]==="run"){const index=original.indexOf("--"),head=index<0?original:original.slice(0,index),oracle=new Command().exitOverride().allowUnknownOption().allowExcessArguments().option("--bin <name>").option("--example <name>").parse(head.slice(1),{from:"user"}).opts<{bin?:string;example?:string}>();if(oracle.bin)expect(observed).toContain(oracle.bin);if(oracle.example)expect(observed.some(arg=>arg.includes(oracle.example!))).toBe(true);expect(observed).not.toContain("--runtime");}}
 const ambiguous={...fixture.facts,packages:fixture.facts.packages.map(row=>({...row,default_run:null}))};expect(()=>projectCargoCompilerPlanningArgumentsV1(["run"],ambiguous)).toThrow();
});

test("Cargo planning verifies the lockfile before locked metadata and repairs one stale failure",async()=>{
 const calls:boolean[]=[],custody:unknown[]=[];registerCargoLockEnsurerV1(async request=>{calls.push(request.force);custody.push(request.lockCustody);return"refreshed";});
 let metadata=0;const stale="error: cannot update the lock file /x/Cargo.lock because --locked was passed to prevent this";
 const control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>{},yieldContinuation:async()=>{}},root="/x";
 const lockCustody={leaseDirectory:"/lease",receiptWorkspace:"/owner",immutable:true};
 const plan=(args:string[],capture:(args:readonly string[])=>unknown)=>captureCargoCompilationGraphV1({workspaceRoot:root,cwd:root,program:"cargo",prefix:[],args,environment:{},maximumOutputBytes:1024,lockCustody},control,{capture:async(_program:string,argv:readonly string[])=>capture(argv)} as unknown as CargoCompilerPlanningPortV1).then(()=>null,error=>error);
 const failure=await plan(["build","--manifest-path","/x/Cargo.toml"],argv=>{if(argv[0]==="metadata"){metadata++;throw new Error(metadata===1?stale:"sentinel after repair");}return{};});
 expect(String(failure)).toContain("sentinel after repair");expect(calls).toEqual([false,true]);expect(custody).toEqual([lockCustody,lockCustody]);expect(metadata).toBe(2);
 calls.length=0;
 const other=await plan(["build"],argv=>{if(argv[0]==="metadata")throw new Error("error: no matching package named `x` found");return{};});
 expect(String(other)).toContain("no matching package");expect(calls).toEqual([false]);
 registerCargoLockEnsurerV1(async()=>"current");
});

test("Cargo planning passes --unit-graph exactly once whether or not the caller already selected it",async()=>{
 registerCargoLockEnsurerV1(async()=>"current");
 const control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>{},yieldContinuation:async()=>{}};
 for(const args of [["build","--manifest-path","/x/Cargo.toml"],["build","--manifest-path","/x/Cargo.toml","-Z","unstable-options","--unit-graph"]]){
  const seen:string[][]=[];
  await captureCargoCompilationGraphV1({workspaceRoot:"/x",cwd:"/x",program:"cargo",prefix:[],args,environment:{},maximumOutputBytes:1024},control,{capture:async(_program:string,argv:readonly string[])=>{seen.push([...argv]);return{};}} as unknown as CargoCompilerPlanningPortV1).catch(()=>null);
  const graph=seen.find(argv=>argv.includes("--unit-graph"));expect(graph?.filter(arg=>arg==="--unit-graph").length).toBe(1);
 }
});

test("Expanded selectors reach the actual unit graph capture unchanged",async()=>{
 registerCargoLockEnsurerV1(async()=>"current");const row=fixture.expandedProjectionCases[0]!,args=["build",...Array(row.declared-1).fill("--locked"),...Array.from({length:row.selectors},(_,index)=>["--config",`profile.prototype.package.p${index}.opt-level=1`]).flat()],seen:string[][]=[];
 const control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>{},yieldContinuation:async()=>{}};
 await captureCargoCompilationGraphV1({workspaceRoot:"/x",cwd:"/x",program:"cargo",prefix:[],args,environment:{},maximumOutputBytes:1024},control,{capture:async(_program:string,argv:readonly string[])=>{seen.push([...argv]);return{};}} as unknown as CargoCompilerPlanningPortV1).catch(()=>null);
 const graph=seen.find(argv=>argv.includes("--unit-graph"));expect(graph?.slice(0,args.length)).toEqual(args);expect(graph?.slice(args.length)).toEqual(["--offline","--unit-graph","-Zunstable-options"]);
});

test("Cargo test and release build planning capture the whole resolved workspace metadata under the shared ceiling",()=>{
 expect(cargoPlanningOutputBytesV1).toBeGreaterThan(16777216);
 const modules=join(import.meta.dirname,"../../../../../");
 for(const path of ["🧪️testing/🦀️cargo/🎯️exact/🟦️.ts","📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts"]){
  const source=readFileSync(join(modules,path),"utf8");
  expect(source,path).toContain("maximumOutputBytes:cargoPlanningOutputBytesV1");
  expect(source,path).not.toContain("maximumOutputBytes:16777216");
 }
});

test("A stale private resolver lock is a concurrent edit that the build retry settles again from a fresh snapshot",async()=>{
 const law=fixture.ownedLockStale,failure=new Error("cargo:planning-capture failed (101)\nerror: "+law.stale);
 expect(cargoLockStaleFailureV1(failure)).toBe(true);expect(cargoLockStaleFailureV1(new Error(law.unrelated))).toBe(false);
 const edit=cargoOwnedLockStaleEditV1(failure,law.source),facts=concurrentEditOfV1(edit,Number.POSITIVE_INFINITY);
 expect(facts?.reason as unknown).toBe(law.expected.reason);expect(facts?.path).toBe(law.expected.path);
 let attempts=0;const value=await retryOnConcurrentEditV1("build",async()=>{if(++attempts===1)throw cargoOwnedLockStaleEditV1(failure,law.source);return attempts;},{});
 expect(value).toBe(2);
});

test("Expanded issued Cargo selectors survive planning projection",()=>{
 const oracle=new Ajv({strict:true}).compile(fixture.projectionArgumentsSchema);
 for(const row of fixture.expandedProjectionCases){const args=["build",...Array(row.declared-1).fill("--locked"),...Array.from({length:row.selectors},(_,index)=>["--config",`profile.prototype.package.p${index}.opt-level=1`]).flat()];expect(args.length,row.name).toBe(row.expected);expect(oracle(args),row.name).toBe(true);expect(projectCargoCompilerPlanningArgumentsV1(args,{}),row.name).toEqual(args);}
 expect(()=>projectCargoCompilerPlanningArgumentsV1(["build","é".repeat(2049)],{})).toThrow("reason=length");
 expect(()=>projectCargoCompilerPlanningArgumentsV1(["build",...Array(300).fill("x".repeat(4096))],{})).toThrow("reason=bytes");
});

test("Projection refusal reports bounded facts without argument values",()=>{
 const oracle=new Ajv({strict:true}).compile(fixture.projectionArgumentsSchema);expect(oracle(["build","--locked"])).toBe(true);
 for(const row of fixture.projectionRefusals){const args:unknown[]=row.kind==="empty"?[]:row.kind==="count"?Array(1537).fill("build"):row.kind==="length"?["build","x".repeat(4097)]:row.kind==="nul"?["build","a\0b"]:["build",null];expect(oracle(args),row.name).toBe(false);let message="";try{projectCargoCompilerPlanningArgumentsV1(args as string[],{});}catch(error){message=(error as Error).message;}expect(message,row.name).toContain(`reason=${row.kind}`);expect(message).toContain(`count=${row.count}`);expect(message).toContain(`maxLength=${row.max}`);expect(message).not.toContain("xxx");}
});

test("Frozen authored planning never closes or repairs a stale lock",async()=>{
 const fixture=await Bun.file(join(import.meta.dirname,"authored.json")).json();expect(new Ajv().validate({type:"object",required:["root","stale"],properties:{root:{type:"string"},stale:{type:"string"}},additionalProperties:false},fixture)).toBe(true);
 const calls:boolean[]=[],seen:string[][]=[];registerCargoLockEnsurerV1(async request=>{calls.push(request.force);return"refreshed";});
 const control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>{},yieldContinuation:async()=>{}};
 try{const failure=await captureCargoCompilationGraphV1({workspaceRoot:fixture.root,cwd:fixture.root,program:"cargo",prefix:[],args:["build","--manifest-path",fixture.root+"/Cargo.toml"],environment:{CARGO_NET_OFFLINE:"true"},maximumOutputBytes:1024,lockCustody:{leaseDirectory:"/lease",receiptWorkspace:"/owner",immutable:true},purpose:"authored-inspect"},control,{capture:async(_program:string,argv:readonly string[])=>{seen.push([...argv]);if(argv[0]==="metadata")throw new Error(fixture.stale);return{};}} as unknown as CargoCompilerPlanningPortV1).then(()=>null,error=>error);
 expect(String(failure)).toContain(fixture.stale);expect(calls).toEqual([]);expect(seen.filter(argv=>argv[0]==="metadata")).toEqual([["metadata","--format-version=1","--locked","--offline","--manifest-path",fixture.root+"/Cargo.toml"]]);
 }finally{registerCargoLockEnsurerV1(async()=>"current");}
});

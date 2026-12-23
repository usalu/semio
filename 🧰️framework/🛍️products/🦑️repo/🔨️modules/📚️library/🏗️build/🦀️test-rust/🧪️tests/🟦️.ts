import {expect,test} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import executionOutcomes from "./execution-outcomes.json" with {type:"json"};
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {homedir,tmpdir} from "node:os";
import {dirname,isAbsolute,join} from "node:path";
import {readyRepoBinaryV1} from "../../🌐️remote-execution/🛰️sidecar/🚦️ready/🟦️.ts";
import {EventEmitter} from "node:events";
import {Readable} from "node:stream";
import type {spawn} from "node:child_process";
import {NATIVE_CARGO_CONTRACT_PIN_V1} from "../../../../../../../🔨️modules/🏃️process/🧪️testing/🦀️cargo/🛤️native/🟦️.ts";
import {runRepoV1,runTestRustCliV1,testRustProgramV1} from "../⌨️command/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import mergeEnvironment from "./merge-environment.json" with {type:"json"};
import automaticTargets from "./automatic-targets.json" with {type:"json"};
import vectors from "./🔣️.json" with {type:"json"};
import {TEST_RUST_POLICY_V1,testRustArgumentsV1,testRustDeclaredCratesV1,testRustFileWorkspaceV1,testRustGroupV1,testRustListArgumentsV1,testRustListingV1,testRustPackagesV1,testRustResolveV1,testRustPartsV1,testRustSelectionV1,testRustTargetV1,testRustTextV1,testRustVerdictsV1,testRustWorkspaceKeyV1,testRustWorkspacesV1,type TestRustPackageV1,type TestRustPartV1,type TestRustTargetV1} from "../🟦️.ts";
import {requireTestToolV1} from "../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";

const ajv=new Ajv({strict:false,allowUnionTypes:true}),validator=(name:string)=>ajv.compile({$schema:schema.$schema,definitions:schema.definitions,$ref:`#/definitions/${name}`});
const packages:TestRustPackageV1[]=Object.entries(vectors.packages).map(([name,tests])=>({package:name,lib:name.replaceAll("-","_"),tests}));
const answer=(path:string):unknown=>{try{return{expected:testRustSelectionV1(path,packages)};}catch(error){return{error:(error as {code?:string}).code};}};

test("the policy and the vectors satisfy the closed schema (Ajv)",()=>{
 expect(validator("Policy")(TEST_RUST_POLICY_V1)).toBe(true);
 expect(validator("Vectors")(vectors)).toBe(true);
 expect(validator("MergeEnvironmentVectors")(mergeEnvironment)).toBe(true);
});

test("every vector: selection, merged command line and per-part verdict",()=>{
 for(const row of vectors.selections)expect(answer(row.path),row.path).toEqual("expected" in row?{expected:row.expected??[]}:{error:row.error});
 for(const row of vectors.arguments)expect(testRustArgumentsV1(row.target as TestRustTargetV1,row.parts),row.id).toEqual(row.expected);
 for(const row of vectors.verdicts)expect(testRustVerdictsV1(row.output,row.parts,TEST_RUST_POLICY_V1,new Map(Object.entries(row.owners??{}).filter((pair):pair is [string,string]=>typeof pair[1]==="string"))).map(part=>part.verdict),row.id).toEqual(row.expected as never);
 for(const row of vectors.workspaces)expect(testRustWorkspacesV1(row.crates,row.known,row.paths),row.id).toEqual(row.expected);
});

test("the independent Python oracle answers every vector the same way",()=>{
 const result=spawnSync(requireTestToolV1("python"),[join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});
 expect(result.status,result.stderr).toBe(0);
 const oracle=JSON.parse(result.stdout) as {selections:unknown[];arguments:unknown[];verdicts:unknown[];sharing:boolean[]};
 expect(oracle.sharing).toEqual(mergeEnvironment.map(row=>row.share));
 expect(oracle.selections).toEqual(vectors.selections.map(row=>answer(row.path)));
 expect(oracle.arguments).toEqual(vectors.arguments.map(row=>[...testRustArgumentsV1(row.target as TestRustTargetV1,row.parts)]));
 expect((oracle as {workspaces?:unknown}).workspaces).toEqual(vectors.workspaces.map(row=>[...testRustWorkspacesV1(row.crates,row.known,row.paths)]));
 expect(oracle.verdicts).toEqual(vectors.verdicts.map(row=>testRustVerdictsV1(row.output,row.parts,TEST_RUST_POLICY_V1,new Map(Object.entries(row.owners??{}).filter((pair):pair is [string,string]=>typeof pair[1]==="string"))).map(part=>part.verdict)));
});

test("a filter that matches zero tests in a binary that ran is named as unmatched, in both languages, and never passes",()=>{
 const row=vectors.verdicts.find(entry=>entry.id==="binary-ran-but-no-test-matched")!,[part]=testRustVerdictsV1(row.output,row.parts);
 expect(part!.verdict).toBe("split");
 expect(part!.unmatched).toEqual(row.unmatched![0]);
 for(const language of ["en","de"] as const)expect(testRustTextV1(language,"unmatched",{filters:part!.unmatched.join(", ")})).toContain("pump::bugdet");
 expect(testRustVerdictsV1(vectors.verdicts.find(entry=>entry.id==="neighbour-did-not-compile")!.output,vectors.verdicts.find(entry=>entry.id==="neighbour-did-not-compile")!.parts)[1]!.unmatched).toEqual([]);
 const oracle=spawnSync(requireTestToolV1("python"),[join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
 expect((JSON.parse(oracle.stdout) as {unmatched:unknown[]}).unmatched).toEqual(vectors.verdicts.map(entry=>testRustVerdictsV1(entry.output,entry.parts,TEST_RUST_POLICY_V1,new Map(Object.entries(entry.owners??{}).filter((pair):pair is [string,string]=>typeof pair[1]==="string"))).map(value=>[...value.unmatched])));
});

test("the command fails with the unmatched filter named when the binary ran no test of that name",async()=>{
 const notices:string[]=[];
 const result=await runTestRustCliV1("/workspace",["--language=en","semio_kernel::pump::bugdet"],{},()=>undefined,{
  packages:async()=>[{id:"k",package:"semio-kernel",lib:"semio_kernel",tests:[]}],fingerprint:async()=>"f",notice:line=>notices.push(line),
  schedule:async request=>{await request.work({jobId:"j",signal:request.signal!,progress:()=>undefined});return {exit:"ok",shared:false};},
  run:async(_a,_r,_e,_s,line)=>{for(const text of ["     Running unittests src/lib.rs (target/debug/deps/semio_kernel-0123456789abcdef)","running 0 tests","test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 9 filtered out; finished in 0.00s"])line(text);return 0;},
 });
 expect(result).toBe(1);
 expect(notices.join("\n")).toContain("pump::bugdet");
 expect(notices.join("\n")).toContain("no test matched");
});

const withIds=(rows:(typeof vectors.resolutions)[number]["packages"])=>rows.map(row=>({...row,id:row.package}));
const resolveRow=(row:(typeof vectors.resolutions)[number])=>{
 try{return{expected:[...testRustResolveV1(row.query,testRustListingV1(row.listing,row.packages),row.packages)]};}catch(error){return{error:(error as {code?:string}).code};}
};

test("every resolution vector: bare names and files resolve through the listing, or fail typed in both languages",()=>{
 expect(validator("Vectors")(vectors)).toBe(true);
 for(const row of vectors.resolutions)expect(resolveRow(row),row.id).toEqual("expected" in row?{expected:row.expected??[]}:{error:row.error});
 for(const key of ["noMatch","ambiguous"] as const)for(const language of ["en","de"] as const)expect(testRustTextV1(language,key,{query:"q",scope:"name",count:2,candidates:"a, b"})).toContain("q");
 const result=spawnSync(requireTestToolV1("python"),[join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});
 expect(result.status,result.stderr).toBe(0);
 expect((JSON.parse(result.stdout) as {resolutions:unknown[]}).resolutions).toEqual(vectors.resolutions.map(resolveRow));
});

test("nested workspaces come from the declared excludes and the ancestors of a file, never from a walk",()=>{
 const children=(manifests:Record<string,string>)=>(directory:string)=>Object.keys(manifests).filter(path=>path.startsWith(directory+"/")&&!path.slice(directory.length+1).includes("/")).map(path=>path.slice(directory.length+1)).sort();
 const declared=(row:(typeof vectors.declarations)[number])=>testRustDeclaredCratesV1(row.root,directory=>(row.manifests as Record<string,string>)[directory],children(row.manifests as Record<string,string>));
 for(const row of vectors.declarations)expect([...declared(row)],row.id).toEqual(row.expected);
 for(const row of vectors.fileWorkspaces){
  const manifests=row.manifests as Record<string,string>,read=(directory:string)=>manifests[directory];
  expect(testRustFileWorkspaceV1(row.file,read,testRustDeclaredCratesV1(manifests[""],read,children(manifests))),row.id).toBe(row.expected);
 }
 const oracle=spawnSync(requireTestToolV1("python"),[join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
 const answer=JSON.parse(oracle.stdout) as {declarations:unknown[];fileWorkspaces:unknown[]};
 expect(answer.declarations).toEqual(vectors.declarations.map(row=>[...declared(row)]));
 expect(answer.fileWorkspaces).toEqual(vectors.fileWorkspaces.map(row=>row.expected));
});

test("the listing run builds only the owners of files, else the workspace",()=>{
 const row=vectors.resolutions[0]!;
 expect(testRustListArgumentsV1(["/w/kernel/src/pump.rs"],row.packages)).toEqual([...TEST_RUST_POLICY_V1.cargo.prefix,"test","-p","semio-kernel","--tests","--no-fail-fast","--","--list"]);
 expect(testRustListArgumentsV1(["splits_at_limit"],row.packages)).toContain("--workspace");
});

test("the command resolves a bare name through the listing, runs the exact path and prints the first failure line",async()=>{
 const notices:string[]=[],calls:string[][]=[],row=vectors.resolutions[0]!;
 const result=await runTestRustCliV1("/workspace",["--language=en","splits_at_limit"],{},()=>undefined,{
  packages:async()=>withIds(row.packages),fingerprint:async()=>"f",notice:line=>notices.push(line),
  schedule:async request=>{await request.work({jobId:"j",signal:request.signal!,progress:()=>undefined});return {exit:"failed",shared:false};},
  run:async(args,_r,_e,_s,line)=>{
   calls.push([...args]);
   const output=args.includes("--list")?row.listing:["     Running unittests src/lib.rs (target/debug/deps/semio_draw_scene-0a0b0c0d0e0f1011)","test batch::tests::splits_at_limit ... FAILED","error[E0308]: mismatched types"," --> src/batch.rs:10:5","test result: FAILED. 0 passed; 1 failed"];
   output.forEach(line);return args.includes("--list")?0:1;
  },
 });
 expect(result).toBe(1);
 expect(calls[0]).toContain("--list");
 expect(calls[1]).toContain("batch::tests::splits_at_limit");
 expect(notices.some(line=>line.startsWith("First failure"))).toBe(true);
});

test("Rust test execution failures precede absent filter diagnostics",async()=>{
 const db=new Database(":memory:");
 try {
  const oracle=db.query("select case when ?2 then 'unmatched' when ?1 <> 0 then 'execution' else 'absent' end as kind");
  for(const row of executionOutcomes){
   expect(oracle.get(row.exitCode,Number(row.binaryStarted))).toEqual({kind:row.expected});
   const notices:string[]=[],output:string[]=[];
   const exit=await runTestRustCliV1("/workspace",["--language=en","--json","semio_kernel::pump::budget"],{},line=>output.push(line),{
    packages:async()=>withIds(packages),fingerprint:async()=>"f",notice:line=>notices.push(line),
    schedule:async request=>{await request.work({jobId:"j",signal:request.signal!,progress:()=>undefined});return {exit:"ok",shared:false};},
    run:async(_a,_r,_e,_s,line)=>{
     if(row.binaryStarted)line("     Running unittests src/lib.rs (target/debug/deps/semio_kernel-0a0b0c0d0e0f1011)");
     if(row.exitCode)line("Tool execution failed");
     return row.exitCode;
    },
   });
   expect(exit).toBe(1);
   const report=notices.join("\n");
   const kind=report.includes("Cargo exited with code")?"execution":report.includes("no test matched")?"unmatched":"absent";
   expect(kind).toBe(row.expected);
   expect(JSON.parse(output[0]!).exit).toBe("failed");
  }
 } finally {db.close();}
});

test("an ambiguous bare name stops the command with exit 2 and names the candidates",async()=>{
 const notices:string[]=[],row=vectors.resolutions[0]!;
 const result=await runTestRustCliV1("/workspace",["--language=de","budget"],{},()=>undefined,{
  packages:async()=>withIds(row.packages),fingerprint:async()=>"f",notice:line=>notices.push(line),
  run:async(_a,_r,_e,_s,line)=>{row.listing.forEach(line);return 0;},
 });
 expect(result).toBe(2);
 expect(notices.join("\n")).toContain("semio_kernel::pump::budget");
 expect(notices.join("\n")).toContain("passt auf 2 Tests");
});

test("each part keeps the lines of its own binary only",()=>{
 const row=vectors.verdicts.find(entry=>entry.id==="merged-pass-fail-missing")!,[kernel,scene]=testRustVerdictsV1(row.output,row.parts);
 expect(kernel!.lines.some(line=>line.includes("pump::budget ... ok"))).toBe(true);
 expect(kernel!.lines.some(line=>line.includes("splits_at_limit"))).toBe(false);
 expect(scene!.lines.some(line=>line.includes("panicked at src/batch.rs"))).toBe(true);
 expect([...kernel!.lines,...scene!.lines].some(line=>line.includes("Compiling"))).toBe(false);
});

test("selections of one call fold into one part per package and binary; mixed target kinds are refused",()=>{
 const selections=["semio_kernel::a","semio_kernel::b","semio_kernel::a","semio_draw_scene::c"].map(path=>testRustSelectionV1(path,packages));
 expect(testRustPartsV1(selections)).toEqual([{package:"semio-kernel",binary:"semio_kernel",filters:["a","b"]},{package:"semio-draw-scene",binary:"semio_draw_scene",filters:["c"]}] as TestRustPartV1[]);
 expect(testRustTargetV1(selections)).toEqual({kind:"lib"});
 expect(()=>testRustTargetV1([...selections,testRustSelectionV1("semio_draw_scene::scene_laws::x",packages)])).toThrow("--test scene_laws");
 for(const part of testRustPartsV1(selections))expect(validator("Part")(part)).toBe(true);
});

test("the merge group separates target kinds, workspaces and Cargo environments and is stable otherwise",()=>{
 const lib=testRustGroupV1({kind:"lib"},"/w","a");
 expect(testRustGroupV1({kind:"lib"},"/w","a")).toBe(lib);
 expect(new Set([lib,testRustGroupV1({kind:"test",name:"x"},"/w","a"),testRustGroupV1({kind:"lib"},"/v","a"),testRustGroupV1({kind:"lib"},"/w","b")]).size).toBe(4);
});

let cargoForComparison:string|undefined;
const metadataOf=(root:string)=>{
 if(cargoForComparison===undefined){
  const repo=readyRepoBinaryV1(homedir(),process.env)??"repo";
  const resolved=spawnSync(repo,["--language=en","tools","exec","--light","rustup","--","which","cargo"],{cwd:import.meta.dir,encoding:"utf8"});
  expect(resolved.status,`${resolved.signal??""} ${resolved.stderr}`).toBe(0);
  const program=resolved.stdout.trim();
  expect(isAbsolute(program)).toBe(true);
  cargoForComparison=program;
 }
 const run=spawnSync(cargoForComparison,["metadata","--format-version=1","--no-deps","--offline","--locked"],{cwd:root,encoding:"utf8"});
 expect(run.status,`${run.signal??""} ${run.stderr}`).toBe(0);
 return JSON.parse(run.stdout);
};

test("packages are read from their manifests: library name, declared and automatic integration tests, autotests off",()=>{
 const root=mkdtempSync(join(tmpdir(),"test-rust-"));
 try{
  writeFileSync(join(root,"Cargo.toml"),'[workspace]\nmembers=["a","b"]\nresolver="2"\n');
  const crate=(directory:string,manifest:string,tests:readonly string[]=[])=>{mkdirSync(join(root,directory,"tests"),{recursive:true});mkdirSync(join(root,directory,"src"));writeFileSync(join(root,directory,"src/lib.rs"),"");writeFileSync(join(root,directory,"Cargo.toml"),manifest.replace("[package]","[package]\nversion=\"0.1.0\"\nedition=\"2021\""));for(const name of tests)writeFileSync(join(root,directory,"tests",name),"");};
  crate("a","[package]\nname = \"semio-a\"\n[lib]\nname = \"a_core\"\n[[test]]\nname = \"laws\"\npath = \"tests/📜️laws.rs\"\n",["📜️laws.rs","smoke.rs","README.md"]);
  crate("b","[package]\nname = \"semio-b\"\nautotests = false\n",["ignored.rs"]);
  const metadata=metadataOf(root);
  metadata.packages.push({id:"external",name:"dependency",targets:[]});
  const read=testRustPackagesV1(metadata);
  expect(read.map(({id,directory,...row})=>row)).toEqual([{package:"semio-a",lib:"a_core",tests:["laws","smoke"]},{package:"semio-b",lib:"semio_b",tests:[]}]);
  expect(read.map(row=>row.directory?.split("/").at(-1))).toEqual(["a","b"]);
  expect(testRustSelectionV1("a_core::laws::x",read)).toMatchObject({package:"semio-a",binary:"laws",target:{kind:"test",name:"laws"},filter:"x"});
  expect(testRustSelectionV1("semio-a::m::t",read)).toMatchObject({package:"semio-a",binary:"a_core",target:{kind:"lib"},filter:"m::t"});
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("every text exists in English and German with identical placeholders",()=>{
 for(const[key,row]of Object.entries(TEST_RUST_POLICY_V1.texts)){
  const names=(text:string)=>[...text.matchAll(/\{([A-Za-z]+)\}/gu)].map(match=>match[1]).sort();
  expect(names(row.de),key).toEqual(names(row.en));
 }
 expect(testRustTextV1("de","verdict",{path:"x",verdict:"ok"})).toBe("test-rust: x ok");
});

test("Cargo automatic integration targets include nested main files and exclude hidden files",()=>{
 const root=mkdtempSync(join(tmpdir(),"rust-targets-"));
 try{
  writeFileSync(join(root,"Cargo.toml"),`[workspace]\n[package]\nname="${automaticTargets.package}"\nversion="0.1.0"\nedition="2021"\n[lib]\nname="${automaticTargets.library}"\n`);
  for(const name of automaticTargets.files){
   const path=join(root,name);
   mkdirSync(dirname(path),{recursive:true});writeFileSync(path,"");
  }
  const packages=testRustPackagesV1(metadataOf(root));
  expect(packages[0]).toMatchObject({package:automaticTargets.package,lib:automaticTargets.library,tests:automaticTargets.expected});
  expect(testRustSelectionV1("custom_crate::nested::case",packages)).toMatchObject({target:{kind:"test",name:"nested"},filter:"case"});
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("one Cargo discovery serves a batch and the scheduler receives its exact test target",async()=>{
 const seen:string[][]=[],output:string[]=[];
 let reads=0;
 const result=await runTestRustCliV1("/workspace",["test-rust","--language=en","--json","custom_crate::nested::one","example-crate::nested::two"],{},line=>output.push(line),{
  packages:async()=>{reads++;return [{id:"fixture",package:"example-crate",lib:"custom_crate",tests:["nested"]}];},
  fingerprint:async()=>"test-fingerprint",notice:()=>undefined,
  schedule:async request=>{await request.work({jobId:"test",signal:request.signal!,progress:()=>undefined});return {exit:"ok",shared:false};},
  run:async(args,_root,_env,_signal,line)=>{
   seen.push([...args]);
   for(const text of ["Running tests/nested/main.rs (target/debug/deps/nested-ab12)","test one ... ok","test two ... ok"])line(text);
   return 0;
  },
 });
 expect(reads).toBe(1);expect(result).toBe(0);
 expect(seen).toEqual([[...testRustArgumentsV1({kind:"test",name:"nested"},[{package:"example-crate",binary:"nested",filters:["one","two"]}])]]);
 expect(JSON.parse(output[0]!)).toMatchObject({target:{kind:"test",name:"nested"},packages:["example-crate"],exit:"ok"});
});

test("a cancelled request never opens the workspace or schedules a child",async()=>{
 const controller=new AbortController();controller.abort();
 const result=await runTestRustCliV1("/workspace",["test-rust","--language=en","custom_crate::test"],{},()=>undefined,{
  signal:controller.signal,packages:async()=>{throw Error("unexpected discovery");},notice:()=>undefined,
 });
 expect(result).toBe(130);
});

test("the Cargo child of a ticket never claims the ticket job, which holds no capacity grant",async()=>{
 const seen:(string|undefined)[]=[];
 const result=await runTestRustCliV1("/workspace",["--language=en","custom_crate::nested::one"],{},()=>undefined,{
  packages:async()=>[{id:"custom-crate",package:"custom-crate",lib:"custom_crate",tests:[]}],
  fingerprint:async()=>"identity",notice:()=>undefined,
  schedule:async request=>{request.environment.SEMIO_SCHEDULED_JOB="ticket-job";await request.work({jobId:"ticket-job",signal:request.signal!,progress:()=>undefined});return {exit:"ok",shared:false};},
  run:async(_args,_root,environment,_signal,line)=>{seen.push(environment.SEMIO_SCHEDULED_JOB);line("     Running unittests src/lib.rs (target/debug/deps/custom_crate-0123456789abcdef)");line("test nested::one ... ok");return 0;},
 });
 expect(result).toBe(0);
 expect(seen).toEqual([undefined]);
});

test("a request retries only packages with unresolved colliding binaries",async()=>{
 const fixture=vectors.verdicts.find(row=>row.id==="same-binary-with-cargo-artifacts")!;
 for(const withArtifacts of [true,false]){
  const calls:string[][]=[];
  const result=await runTestRustCliV1("/workspace",["--language=en","fixture-left::laws::check","fixture-right::laws::check"],{},()=>undefined,{
   packages:async()=>Object.entries(fixture.owners!).map(([id,name])=>({id,package:name!,lib:name!,tests:["laws"]})),
   fingerprint:async()=>"identity",notice:()=>undefined,
   schedule:async request=>{await request.work({jobId:"fixture",signal:request.signal!,progress:()=>undefined});return {exit:"ok",shared:false};},
   run:async(args,_root,_env,_signal,line)=>{
    calls.push([...args]);
    const combined=args.includes("--message-format=json-render-diagnostics");
    const output=combined?fixture.output.slice(withArtifacts?0:2):args.includes("fixture-left")?fixture.output.slice(2,4):fixture.output.slice(4);
    output.forEach(line);return output.some(text=>text.endsWith("FAILED"))?1:0;
   },
  });
  expect(result).toBe(1);
  expect(calls.map(args=>args.filter(arg=>arg.startsWith("fixture-")))).toEqual(withArtifacts?[["fixture-left","fixture-right"]]:[["fixture-left","fixture-right"],["fixture-left"],["fixture-right"]]);
 }
});

test("concurrent requests share only matching declared test environments",async()=>{
 const group=async(environment:NodeJS.ProcessEnv)=>{
  let recorded:string|undefined;
  await runTestRustCliV1("/workspace",["--language=en","crate::check"],environment,()=>undefined,{
   packages:async()=>[{id:"fixture",package:"crate",lib:"crate",tests:[]}],
   fingerprint:async()=>"fingerprint",notice:()=>undefined,
   schedule:async request=>{recorded=request.merge?.group;return {exit:"ok",shared:false};},
  });
  return recorded;
 };
 for(const row of mergeEnvironment){
  const left=await group(row.left),right=await group(row.right);
  expect(left!==undefined&&left===right,row.name).toBe(row.share);
 }
});

test("requests of different Cargo workspaces never share a merge group",async()=>{
 const group=async(path:string)=>{
  let recorded:string|undefined;
  await runTestRustCliV1("/workspace",["--language=en",path],{},()=>undefined,{
   packages:async()=>[{id:"a",package:"root-crate",lib:"root_crate",tests:[]},{id:"b",package:"nested-crate",lib:"nested_crate",tests:[],workspace:"nested/Cargo.toml"}],
   fingerprint:async()=>"fingerprint",notice:()=>undefined,
   schedule:async request=>{recorded=request.merge?.group;return {exit:"ok",shared:false};},
  });
  return recorded;
 };
 const root=await group("root_crate::check"),nested=await group("nested_crate::check");
 expect(root).toBeDefined();expect(nested).toBeDefined();expect(nested).not.toBe(root);
 expect(testRustWorkspaceKeyV1([testRustSelectionV1("nested_crate::check",[{package:"nested-crate",lib:"nested_crate",tests:[],workspace:"nested/Cargo.toml"}])],[{package:"nested-crate",lib:"nested_crate",tests:[],workspace:"nested/Cargo.toml"}])).toBe("nested/Cargo.toml");
});

test("the nested repo calls run the native entry in a clean public caller environment, never the bootstrap launcher",async()=>{
 const calls:{program:string;args:readonly string[];env:NodeJS.ProcessEnv}[]=[];
 const fake=((program:string,args:readonly string[],options:{env:NodeJS.ProcessEnv})=>{
  calls.push({program,args,env:options.env});
  const child=new EventEmitter() as EventEmitter&{stdout:Readable;stderr:Readable;kill:()=>void};
  child.stdout=Readable.from(["cargo\n"]);child.stderr=Readable.from([]);child.kill=()=>{};
  setTimeout(()=>child.emit("close",0,null),5);
  return child;
 }) as unknown as typeof spawn;
 const dirty={PATH:process.env.PATH,SEMIO_SCRIPT_PROCESS_INVOCATION:"x",SEMIO_SOURCE_SNAPSHOT:"y",SEMIO_SOURCE_SNAPSHOT_USED:"y",SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT:"y"};
 const lines:string[]=[];
 expect(await runRepoV1(["cargo","--","check"],import.meta.dir,dirty,new AbortController().signal,line=>lines.push(line),undefined,fake,()=>"/native/repo")).toBe(0);
 expect(await runRepoV1(["cargo"],import.meta.dir,{...dirty,SEMIO_REPO_BINARY:"/explicit/repo"},new AbortController().signal,()=>{},undefined,fake,()=>"/native/repo")).toBe(0);
 expect(calls.map(call=>call.program)).toEqual(["/native/repo","/explicit/repo"]);
 expect(lines).toEqual(["cargo"]);
 for(const call of calls){
  for(const name of ["SEMIO_SCRIPT_PROCESS_INVOCATION","SEMIO_SOURCE_SNAPSHOT","SEMIO_SOURCE_SNAPSHOT_USED","SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT"])expect(call.env[name]).toBeUndefined();
  expect(call.env.SEMIO_REPO_BINARY).toBe(call.program);
  expect(call.env.SEMIO_NATIVE_CARGO_CONTRACT_SHA256).toBe(NATIVE_CARGO_CONTRACT_PIN_V1);
 }
 expect(testRustProgramV1({},()=>undefined)).toBe("repo");
 expect(testRustProgramV1({SEMIO_REPO_BINARY:""},()=>"/native/repo")).toBe("/native/repo");
});

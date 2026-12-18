import {afterAll,expect,test} from "bun:test";
import {spawn,spawnSync} from "node:child_process";
import {finished} from "node:stream/promises";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {homedir,tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {Readable} from "node:stream";
import {fileURLToPath} from "node:url";
import {readCargoCompilationGraphV1} from "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🕸️units/🟦️.ts";
import {rebaserV1} from "../../🔌️invocation/🟦️.ts";
import {registerCargoClosePlannerV1} from "../../../../../../../../🔨️modules/🏃️process/🦀️cargo-workspace/🟦️.ts";
import {captureCargoCompilationPlanV1} from "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🕸️units/📥️capture/🟦️.ts";
import {closePlanningV1,planCargoClosureV1,rebaseStreamV1,swapManifestArgumentV1} from "../🟦️.ts";
import swapCases from "./🧫️fixtures/🔣️manifest-swap.json" with {type:"json"};

/** 🧪️ Contract: the metadata and the unit graph of a closed workspace, brought back to checkout paths, give the same compilation graph as the whole workspace (equal units, equal identities), the metadata names exactly the packages the closure reaches with the facts of the whole answer, and a broken or missing member outside the closure refuses the whole workspace only. */
const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});

function findCargo():string|undefined{
 if(process.env.SEMIO_TEST_CARGO)return process.env.SEMIO_TEST_CARGO;
 const base=join(process.env.RUSTUP_HOME??join(homedir(),".rustup"),"toolchains");
 try{
  const channel=/^channel\s*=\s*"([^"]+)"/mu.exec(readFileSync(join(fileURLToPath(new URL("../../../../../../../../../",import.meta.url)),"rust-toolchain.toml"),"utf8"))?.[1],name=readdirSync(base).find(row=>channel!==undefined&&row.startsWith(channel));
  if(name!==undefined&&existsSync(join(base,name,"bin","cargo")))return join(base,name,"bin","cargo");
 }catch{}
 try{const name=readdirSync(base).find(row=>row.startsWith("stable"));if(name!==undefined)return join(base,name,"bin","cargo");}catch{}
 return undefined;
}
const cargo=findCargo(),real=cargo===undefined||process.platform==="win32"?test.skip:test;
const environmentOf=(home:string)=>({...Object.fromEntries(Object.entries(process.env).filter(([name])=>!/^(RUSTC|RUSTC_WRAPPER|RUSTC_WORKSPACE_WRAPPER|RUSTFLAGS|RUSTDOC|CARGO_.*|SEMIO_.*)$/u.test(name))),HOME:home,CARGO_HOME:join(homedir(),".cargo"),PATH:`${dirname(cargo??"")}:${process.env.PATH}`,RUSTC:join(dirname(cargo??""),"rustc"),CARGO_UNSTABLE_FEATURE_UNIFICATION:"true",CARGO_RESOLVER_FEATURE_UNIFICATION:"selected",CARGO_TERM_COLOR:"never"});
const run=(args:readonly string[],cwd:string)=>spawnSync(cargo!,[...args],{cwd,encoding:"utf8",maxBuffer:256*1024*1024,env:environmentOf(join(cwd,".home"))});
function write(root:string,files:Readonly<Record<string,string>>):void{for(const [path,text] of Object.entries(files)){mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);}}
const crate=(name:string,body="")=>`[package]\nname="${name}"\nversion="0.1.0"\nedition="2021"\n${body}\n`;
const member=(name:string,body="")=>`[package]\nname="${name}"\nversion.workspace=true\nedition.workspace=true\n${body}\n`;

function fixture():string{
 const root=realpathSync(mkdtempSync(join(process.platform==="win32"?tmpdir():"/tmp","planning-")));scratch.push(root);
 write(root,{
  "Cargo.toml":`[workspace]\nresolver="2"\nmembers=["crates/*"]\n[workspace.package]\nversion="0.3.0"\nedition="2021"\n[profile.dev]\nopt-level=1\n`,
  "crates/app/Cargo.toml":member("app",`[dependencies]\nlib={path="../🧱️lib"}\nleaf={path="../../libs/leaf"}\n[dev-dependencies]\ntestkit={path="../../libs/testkit"}\n`),
  "crates/app/build.rs":`fn main(){println!("cargo:rustc-env=BUILT=1");}\n`,
  "crates/app/src/lib.rs":`pub fn f()->u32{lib::f()+leaf::f()}\n`,
  "crates/🧱️lib/Cargo.toml":member("lib",`[features]\nextra=[]\n[dependencies]\nleaf={path="../../libs/leaf"}\n`),
  "crates/🧱️lib/src/lib.rs":`pub fn f()->u32{leaf::f()}\n`,
  "crates/other/Cargo.toml":member("other",`[dependencies]\nlib={path="../🧱️lib",features=["extra"]}\n`),
  "crates/other/src/lib.rs":"",
  "libs/leaf/Cargo.toml":crate("leaf"),"libs/leaf/src/lib.rs":"pub fn f()->u32{1}\n",
  "libs/testkit/Cargo.toml":crate("testkit"),"libs/testkit/src/lib.rs":"",
 });
 const locked=run(["generate-lockfile","--offline","--manifest-path",join(root,"Cargo.toml")],root);
 if(locked.status!==0)throw Error(locked.stderr);
 return root;
}

const selection=(root:string)=>["build","--locked","--manifest-path",join(root,"Cargo.toml"),"-p","app","--lib"];
const closing=(root:string,args:readonly string[]=selection(root))=>{
 const answer=closePlanningV1({root,cwd:root,args,environment:environmentOf(join(root,".home")),directory:join(root,"..",`gen-${process.pid}`)});
 scratch.push(join(root,"..",`gen-${process.pid}`));
 if(answer.kind!=="closed")throw Error(answer.notice);
 return answer;
};
const json=(args:readonly string[],cwd:string):any=>{const answer=run(args,cwd);if(answer.status!==0)throw Error(answer.stderr);return JSON.parse(answer.stdout);};
const metadataArguments=(manifest:string)=>["metadata","--format-version=1","--locked","--offline","--manifest-path",manifest];
const graphArguments=(manifest:string)=>["build","--locked","--manifest-path",manifest,"-p","app","--lib","-Z","unstable-options","--unit-graph"];

test("the manifest swap follows the cases and the independent Python model",()=>{
 const python=spawnSync("uv",["run","--no-project","--python","3.12","python","-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))],{input:JSON.stringify(swapCases),encoding:"utf8"});
 expect(python.status,python.stderr).toBe(0);
 const oracle=JSON.parse(python.stdout) as (string[]|null)[];
 swapCases.forEach((row,index)=>{expect(swapManifestArgumentV1(row.args,row.target)??null,row.name).toEqual(row.expected);expect(oracle[index],row.name).toEqual(row.expected);});
});

test("the rebased stream gives the checkout path whatever the chunking and the multi-byte split",async()=>{
 const from="/g/ab/🧱️w",to="/real/root",text=`{"id":"path+file://${encodeURI(from)}#x","p":"${from}/crates/🧱️lib/src/lib.rs"}\n`.repeat(3),bytes=Buffer.from(text);
 const expected=text.split(from).join(to).split(encodeURI(from)).join(encodeURI(to));
 for(const size of [1,2,3,5,11,bytes.length]){
  const chunks:Buffer[]=[];for(let at=0;at<bytes.length;at+=size)chunks.push(bytes.subarray(at,at+size));
  let out="";for await(const part of rebaseStreamV1(Readable.from(chunks),rebaserV1(from,to)))out+=part;
  expect(out,String(size)).toBe(expected);
 }
});

real("closed metadata names exactly the closure with the facts of the whole answer and every path in the checkout",()=>{
 const root=fixture(),closed=closing(root),whole=json(metadataArguments(join(root,"Cargo.toml")),root),swapped=closed.arguments(metadataArguments(join(root,"Cargo.toml")))!;
 const narrow=closed.value(json(swapped,root)),wholeIds=new Map<string,any>(whole.packages.map((row:any)=>[row.id,row]));
 expect(JSON.stringify(narrow).includes(closed.generated)).toBe(false);
 expect(narrow.workspace_root).toBe(root);
 const nodes=new Map<string,any>(whole.resolve.nodes.map((row:any)=>[row.id,row]));
 const reach=new Set<string>();const visit=(id:string):void=>{if(reach.has(id))return;reach.add(id);for(const edge of nodes.get(id).deps)visit(edge.pkg);};
 for(const id of narrow.workspace_members)visit(id);
 for(const row of whole.packages)if(row.name==="app"||row.name==="lib"||row.name==="leaf"||row.name==="testkit")reach.add(row.id);
 expect(new Set(narrow.packages.map((row:any)=>row.id))).toEqual(reach);
 expect(narrow.workspace_members.map((id:string)=>wholeIds.get(id).name).sort()).toEqual(["app","leaf","lib","testkit"]);
 for(const row of narrow.packages)expect(row,row.name).toEqual(wholeIds.get(row.id));
 for(const node of narrow.resolve.nodes){const other=nodes.get(node.id);expect(node.deps,node.id).toEqual(other.deps);expect(node.dependencies,node.id).toEqual(other.dependencies);for(const feature of node.features)expect(other.features,node.id).toContain(feature);}
 const lib=narrow.resolve.nodes.find((row:any)=>row.id.endsWith("#lib@0.3.0"));
 expect(lib.features).toEqual([]);expect(nodes.get(lib.id).features).toEqual(["extra"]);
});

real("the unit graph and the compilation graph of a closed workspace equal the whole workspace",()=>{
 const root=fixture(),closed=closing(root),manifest=join(root,"Cargo.toml");
 const wholeUnits=json(graphArguments(manifest),root),closedUnits=closed.value(json(closed.arguments(graphArguments(manifest))!,root));
 expect(closedUnits).toEqual(wholeUnits);
 const wholeMetadata=json(metadataArguments(manifest),root),closedMetadata=closed.value(json(closed.arguments(metadataArguments(manifest))!,root));
 const wholeGraph=readCargoCompilationGraphV1(wholeUnits,wholeMetadata,root),closedGraph=readCargoCompilationGraphV1(closedUnits,closedMetadata,root);
 expect(closedGraph).toEqual(wholeGraph);
 expect(closedGraph.units.length).toBeGreaterThan(3);
});

real("a broken and a missing member refuse the whole workspace and not the closed one",()=>{
 const root=fixture(),manifest=join(root,"Cargo.toml");
 write(root,{"crates/broken/Cargo.toml":"[package\nname=","crates/broken/src/lib.rs":""});
 const whole=run(metadataArguments(manifest),root);
 expect(whole.status).not.toBe(0);expect(whole.stderr).toContain("broken");
 const closed=closing(root),metadata=closed.value(json(closed.arguments(metadataArguments(manifest))!,root)),units=closed.value(json(closed.arguments(graphArguments(manifest))!,root));
 expect(metadata.workspace_members.length).toBe(4);
 expect(readCargoCompilationGraphV1(units,metadata,root).units.length).toBeGreaterThan(3);
});

real("a metadata that wants the member list or a stale lock stays on the whole workspace",()=>{
 const root=fixture(),closed=closing(root);
 expect(closed.arguments(["metadata","--no-deps","--manifest-path",join(root,"Cargo.toml")])).toBeUndefined();
 writeFileSync(join(root,"Cargo.lock"),"stale");
 const answer=closePlanningV1({root,cwd:root,args:selection(root),environment:environmentOf(join(root,".home")),directory:join(root,"..",`gen-${process.pid}`)});
 expect(answer.kind).toBe("full");
});

real("the plan of a pass equals the whole-workspace plan and proceeds past a broken member",async()=>{
 const root=fixture(),manifest=join(root,"Cargo.toml"),environment=environmentOf(join(root,".home"));
 const port={cfg:async()=>["debug_assertions","target_os=\"linux\""],sourceInputs:async()=>[],compiler:async()=>({program:join(dirname(cargo!),"rustc"),digest:"a".repeat(64),hostTriple:"x86_64-unknown-linux-gnu",cargoProgram:cargo!}),capture:async(program:string,args:readonly string[],cwd:string)=>{const answer=spawnSync(program,[...args],{cwd,encoding:"utf8",maxBuffer:256*1024*1024,env:environment});if(answer.status!==0)throw Error(answer.stderr);return JSON.parse(answer.stdout);}} as unknown as Parameters<typeof captureCargoCompilationPlanV1>[2];
 const control={signal:new AbortController().signal,publish:async()=>{},yieldContinuation:async()=>{},remainingMilliseconds:()=>null} as unknown as Parameters<typeof captureCargoCompilationPlanV1>[1];
 const request={workspaceRoot:root,cwd:root,program:cargo!,prefix:["-Zunstable-options"].slice(0,0),args:["build","--locked","--manifest-path",manifest,"-p","app","--lib"],environment:{...environment,SEMIO_COMPILER_RESOURCE_ROOT:join(root,"res")},maximumOutputBytes:1<<26};
 registerCargoClosePlannerV1(()=>undefined);
 const whole=await captureCargoCompilationPlanV1(request,control,port);
 registerCargoClosePlannerV1(planCargoClosureV1);
 const closed=await captureCargoCompilationPlanV1(request,control,port);
 expect(closed.graph).toEqual(whole.graph);
 expect(JSON.stringify(closed.metadata).includes("/.cache/w/")).toBe(false);
 write(root,{"crates/broken/Cargo.toml":"[package\nname=","crates/broken/src/lib.rs":""});
 registerCargoClosePlannerV1(()=>undefined);
 await expect(captureCargoCompilationPlanV1(request,control,port)).rejects.toThrow();
 registerCargoClosePlannerV1(planCargoClosureV1);
 expect((await captureCargoCompilationPlanV1(request,control,port)).graph).toEqual(whole.graph);
});

real("a closing handed to the plan equals the planner of the request and the closed compile prints checkout paths only",async()=>{
 const root=fixture(),manifest=join(root,"Cargo.toml"),environment=environmentOf(join(root,".home")),args=["build","--locked","--manifest-path",manifest,"-p","app","--lib","--message-format=json"];
 write(root,{"crates/broken/Cargo.toml":"[package\nname=","crates/broken/src/lib.rs":""});
 const closed=closing(root,args),seen:string[][]=[];
 const port={cfg:async()=>[],sourceInputs:async()=>[],compiler:async()=>({program:join(dirname(cargo!),"rustc"),digest:"a".repeat(64),hostTriple:"x86_64-unknown-linux-gnu",cargoProgram:cargo!}),capture:async(_program:string,vector:readonly string[],cwd:string)=>{seen.push([...vector]);const run=spawnSync(cargo!,[...vector],{cwd,encoding:"utf8",env:environment,maxBuffer:256*1024*1024});if(run.status!==0)throw Error(run.stderr.split("\n")[0]);return JSON.parse(run.stdout);}} as unknown as Parameters<typeof captureCargoCompilationPlanV1>[2];
 const control={signal:new AbortController().signal,publish:async()=>{},yieldContinuation:async()=>{},remainingMilliseconds:()=>null} as unknown as Parameters<typeof captureCargoCompilationPlanV1>[1];
 registerCargoClosePlannerV1(()=>{throw Error("the planner must not run when a closing is handed over");});
 const plan=await captureCargoCompilationPlanV1({workspaceRoot:root,cwd:root,program:cargo!,prefix:[],args,environment,maximumOutputBytes:1<<26,closing:closed},control,port);
 registerCargoClosePlannerV1(planCargoClosureV1);
 expect(plan.graph.units.length).toBeGreaterThan(1);
 expect(seen.filter(row=>!row.includes("config")).every(row=>row.includes(closed.manifest))).toBe(true);
 expect(JSON.stringify(plan.graph)).not.toContain(closed.generated);
 const child=spawn(cargo!,[...closed.invocation.args],{cwd:root,env:{...environment,CARGO_TARGET_DIR:join(root,"target")},stdio:["ignore","pipe","pipe"]}),out=closed.stream(child.stdout),err=closed.stream(child.stderr),lines:string[]=[],errors:string[]=[];
 out.on("data",chunk=>lines.push(String(chunk)));err.on("data",chunk=>errors.push(String(chunk)));
 const [status]=await Promise.all([new Promise<number|null>(done=>child.once("close",done)),finished(out),finished(err)]);
 const text=lines.join("");
 expect(status).toBe(0);expect(text).not.toContain(closed.generated);expect(errors.join("")).not.toContain(closed.generated);
 const artifacts=text.split("\n").filter(Boolean).map(line=>JSON.parse(line)).filter(row=>row.reason==="compiler-artifact");
 expect(artifacts.length).toBeGreaterThanOrEqual(2);
 expect(artifacts.every(row=>String(row.manifest_path).startsWith(root+"/"))).toBe(true);
});

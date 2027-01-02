/** 🔭️ Contract: a job with exactly one component brings home one file with the two receipt digests its compile was observed to have, made by the functions of the repository from every unit Cargo reported, restored ones included. The digest of the sources is that of a normal build of the same source in any folder; the other one is what the functions give for exactly these units, as the independent Python model computes from the same files. A report or a source list that is not complete gives no file, a reason in both languages and the pack all the same. */
import{spawnSync}from"node:child_process";
import{createHash}from"node:crypto";
import{existsSync,mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync}from"node:fs";
import{homedir,tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{expect,test}from"bun:test";
import{compileJsonSchemaSubset}from"../../../../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import{unitCacheRootV1}from"../../../../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🚪️launch/🟦️.ts";
import{lanePathsV1}from"../../../../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🟦️.ts";
import{cargoDepInfoV1}from"../../../../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧭️remap/🟦️.ts";
import{repositoryCompilerLayoutV1}from"../../../../../../../../⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📍️layout/🟦️.ts";
import{cargoProvenancePhysicalControlV1,writeCompletedCargoInvocationProvenanceV1}from"../../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🟦️.ts";
import{CurrentPhysicalOwnerV1}from"../../../../../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/📁️current/🟦️.ts";
import{componentProvenanceDigestsV1}from"../../../../../../../../../../../💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🟦️.ts";
import{carriedCargoArgumentsV1}from"../../../🟦️.ts";
import{runCarriedToolV1}from"../../🏃️runner/🟦️.ts";
import{carriedToolJobV1,carriedToolPathsV1,carriedToolTextV1,carriedToolV1,type CarriedToolPlanV1}from"../../🟦️.ts";
import schema from"../../🧬️schema/🔣️.json"with{type:"json"};
import{observeCarriedComponentV1,type CarriedObservationV1}from"../🟦️.ts";
import vectors from"./🔣️.json"with{type:"json"};

type Change=Readonly<{restored?:boolean;fresh?:boolean;end?:boolean|null;torn?:boolean;ran?:boolean;listless?:string;gone?:string;whole?:boolean;elsewhere?:boolean;homeless?:boolean;other?:boolean;late?:boolean}>;
const cases=vectors.cases as unknown as readonly Readonly<{name:string;change:Change;refusal:string|null;observed:CarriedObservationV1["observed"]}>[];
const pack=carriedToolV1("component-pack")!,limits=pack.observation!,python=process.platform==="win32"?"python":"python3",model=join(import.meta.dir,"🐍️.py"),toolchain=`rustc 1.99.0 (${"a".repeat(40)})`,signal=new AbortController().signal,target="wasm32-wasip2",values={action:"build",configuration:"release",packages:"semio-a",target,workspace:["hub"],artifactTool:"component-pack"};
const sha=(path:string):string=>createHash("sha256").update(readFileSync(path)).digest("hex"),put=(path:string,text:string):void=>{mkdirSync(dirname(path),{recursive:true});writeFileSync(path,text);};
const scratch=async(work:(root:string)=>Promise<void>):Promise<void>=>{const root=realpathSync(mkdtempSync(join(tmpdir(),"semio-observation-")));try{await work(root);}finally{rmSync(root,{recursive:true,force:true});}};

function lay(tree:string,store:string,change:Change={}){
 const{build,target:outputs}=lanePathsV1(unitCacheRootV1(store),"pa1b2c"),cargoHome=repositoryCompilerLayoutV1(store,"release").homeDirectory,registry=join(cargoHome,"registry","src","index"),hub=join(tree,"hub"),lines:string[]=[],captures:string[]=[];
 for(const[path,text]of Object.entries(vectors.tree))put(join(tree,path),text);
 for(const[path,text]of Object.entries(vectors.registry))put(join(registry,path),text);
 const units=vectors.units.map((unit,index)=>{
  const at=(path:string)=>join(unit.registry?registry:tree,path),name=unit.package.replaceAll("-","_"),script=unit.kind==="custom-build",last=unit.kind==="cdylib",folder=join(build,...unit.host?[]:[target],"release","build",unit.package,`000${index}`,"out");
  const output=last?join(outputs,target,"release",`${name}.wasm`):join(folder,script?"build_script_build":`lib${name}-1111.rlib`),list=last?join(outputs,target,"release",`${name}.d`):join(folder,script?"build_script_build.d":`${name}-1111.d`),sources=unit.sources.map(at);
  put(output,`built ${unit.package} ${unit.kind}`);
  const kept=`${list}: ${unit.sources.map(path=>unit.registry||change.whole?at(path):path).join(" ")}\n`,spelled=`${list}: ${sources.map(path=>unit.registry?path:path.startsWith(hub+"/")?path.slice(hub.length+1):`../${path.slice(tree.length+1)}`).join(" ")}\n`;
  put(list,change.restored&&!last?cargoDepInfoV1(kept.replace("-1111.d","-2222.d"),{canonical:"-2222",cargo:"-1111",frame:tree,cargoCwd:hub}):spelled);
  if(change.listless===unit.package)rmSync(list);
  const manifest=at(unit.manifest),id=unit.registry?`registry+https://index#${unit.package}@1.0.0`:`path+file://${dirname(manifest)}#${unit.package}@0.1.0`;
  lines.push(JSON.stringify({reason:"compiler-artifact",package_id:id,manifest_path:change.homeless&&unit.registry?join("/elsewhere",unit.manifest):manifest,target:{name:script?"build-script-build":name,kind:[unit.kind],src_path:sources[0]},filenames:[change.elsewhere&&unit.registry?output.replace("pa1b2c","pffffff"):output],executable:null,fresh:change.fresh===true}));
  if(script&&change.ran!==false){const out=join(build,target,"release","build",unit.package,"run","out"),capture=join(out,"semio-runtime-resource-inputs.jsonl");put(capture,"\n");captures.push(capture);lines.push(JSON.stringify({reason:"build-script-executed",package_id:id,cfgs:[],env:[],out_dir:out}));}
  return{manifest,inputs:sources,artifacts:[output]};
 });
 if(change.gone)rmSync(join(tree,change.gone));
 if(change.torn)lines.splice(1,0,'{"reason":"compiler-art');
 if(change.end!==null)lines.push(JSON.stringify({reason:"build-finished",success:change.end??true}));
 const wasm=join(outputs,target,"release","semio_a.wasm");
 return{build,cargoHome,wasm,messages:lines.join("\n")+"\n",manifest:join(hub,"Cargo.toml"),units,captures};
}
type Laid=ReturnType<typeof lay>;

function modelled(laid:Laid,repository:string,cwd:string):Readonly<{sourceTreeDigest:string;provenanceSha256:string}>{
 const ran=spawnSync(python,["-I",model,"--digests"],{input:JSON.stringify({repository,build:laid.build,cargoHome:laid.cargoHome,home:homedir(),cwd,manifest:laid.manifest,units:laid.units,captures:laid.captures}),encoding:"utf8"});
 expect(ran.status,ran.stderr).toBe(0);
 return JSON.parse(ran.stdout);
}

async function normal(root:string,change:Change={}){
 const laid=lay(root,join(root,".cache","b","r","m"),change),messages=laid.messages.split("\n").filter(Boolean).map(line=>JSON.parse(line)),control=()=>cargoProvenancePhysicalControlV1({cancelled:()=>false,onProgress:()=>{}});
 const staged=await writeCompletedCargoInvocationProvenanceV1(join(root,".cache","receipt.json"),{manifest:laid.manifest,cwd:root,command:"cargo",args:["build","--target",target,"--release","--manifest-path",laid.manifest],buildDirectory:laid.build,builtAtMs:Date.now(),status:0,cancelled:false,units:messages.filter(row=>row.reason==="compiler-artifact").map(message=>({message,evidence:{version:1,kind:"discovery",paths:[],producer:null}})),buildScripts:messages.filter(row=>row.reason==="build-script-executed")},new Map(),laid.cargoHome,()=>new CurrentPhysicalOwnerV1(root,control()));
 return{digests:componentProvenanceDigestsV1(staged,{repository:root,build:laid.build,cargoHome:laid.cargoHome}),laid};
}

function carry(checkout:string,change:Change={}){
 put(join(checkout,"Cargo.toml"),"[workspace]\n# the worker's own checkout\n");
 const tree=join(checkout,".cache","f","w","0","t"),store=join(checkout,".cache","b","r","m"),laid=lay(tree,store,change),work=join(dirname(tree),"artifact-tool"),plan:CarriedToolPlanV1={version:1,tool:pack.id,repo:"/r/repo",tree,work,component:{words:carriedCargoArgumentsV1(values,tree),packages:["semio-a"],target,configuration:"release"}};
 return{tree,laid,plan,place:{store,cwd:checkout,toolchain:()=>toolchain},component:{name:"semio_a.wasm",sha256:change.other?"0".repeat(64):sha(laid.wasm),bytes:readFileSync(laid.wasm).length}};
}

test("the fixture is the one the model renders, and the limits of the row hold the largest file",()=>{
 expect(spawnSync(python,["-I",model,"--check"]).status).toBe(0);
 const long="x".repeat(255),widest={version:1,package:"a".repeat(100),target:"t".repeat(100),configuration:"c".repeat(100),toolchain:"r".repeat(200),component:{name:long,sha256:"0".repeat(64),bytes:Number.MAX_SAFE_INTEGER},sourceTreeDigest:"0".repeat(64),provenanceSha256:"0".repeat(64),observed:{units:1,fresh:0,started:1,buildScriptRuns:0}};
 expect(compileJsonSchemaSubset({$ref:"#/definitions/Observation"},schema as never).validate(widest)).toEqual([]);
 expect(Buffer.byteLength(JSON.stringify(widest,null,2))*4).toBeLessThan(limits.bytes);
});

for(const row of cases)test(`one compile: ${row.name}`,()=>scratch(async root=>{
 const{tree,laid,plan,place,component}=carry(join(root,"worker"),row.change),file=carriedToolPathsV1(plan.work).observed("semio-a");
 let asked=0;
 const reason=await observeCarriedComponentV1({plan,component,messages:laid.messages,limits,signal,place,...row.change.late?{now:()=>asked++===0?0:limits.seconds*1000+1}:{}});
 expect(existsSync(file)).toBe(row.refusal===null);
 if(row.refusal!==null){
  const pattern=(language:"en"|"de")=>new RegExp(`^${(schema.messages[language]as Record<string,string>)[row.refusal!]!.split(/\{\w+\}/u).map(part=>part.replace(/[.*+?^${}()|[\]\\]/gu,"\\$&")).join(".+")}$`,"u");
  expect(reason?.en).toMatch(pattern("en"));expect(reason?.de).toMatch(pattern("de"));
  return;
 }
 expect(reason).toBeUndefined();
 const value=JSON.parse(readFileSync(file,"utf8"))as CarriedObservationV1,expected=modelled(laid,tree,place.cwd);
 expect(compileJsonSchemaSubset({$ref:"#/definitions/Observation"},schema as never).validate(value)).toEqual([]);
 expect(value).toEqual({version:1,package:"semio-a",target,configuration:"release",toolchain,component,...expected,observed:row.observed});
 expect(value.sourceTreeDigest).toBe(vectors.sourceTreeDigest);
}));

test("the digest of the sources is that of a normal build in any folder, compiled or restored; the provenance of a lane is its own",()=>scratch(async root=>{
 const near=await normal(join(root,"near")),far=await normal(join(root,"a","deeper","checkout")),restored=await normal(join(root,"restored"),{restored:true});
 for(const{digests}of[near,far,restored])expect(digests.sourceTreeDigest).toBe(vectors.sourceTreeDigest);
 expect(modelled(near.laid,join(root,"near"),join(root,"near"))).toEqual(near.digests);
 for(const change of[{},{restored:true}]){
  const{laid,plan,place,component}=carry(join(root,`worker-${Object.keys(change).length}`),change);
  expect(await observeCarriedComponentV1({plan,component,messages:laid.messages,limits,signal,place})).toBeUndefined();
  const value=JSON.parse(readFileSync(carriedToolPathsV1(plan.work).observed("semio-a"),"utf8"))as CarriedObservationV1;
  expect(value.sourceTreeDigest).toBe(near.digests.sourceTreeDigest);expect(value.provenanceSha256).not.toBe(near.digests.provenanceSha256);
 }
}));

test("a source that a restored unit alone read moves the digest",()=>scratch(async root=>{
 const{laid,plan,place,component,tree}=carry(join(root,"worker"),{restored:true});
 writeFileSync(join(tree,"lib/b/more.rs"),"pub fn b() { /* other */ }\n");
 expect(await observeCarriedComponentV1({plan,component,messages:laid.messages,limits,signal,place})).toBeUndefined();
 const value=JSON.parse(readFileSync(carriedToolPathsV1(plan.work).observed("semio-a"),"utf8"))as CarriedObservationV1;
 expect(value.sourceTreeDigest).not.toBe(vectors.sourceTreeDigest);expect(value).toMatchObject(modelled(laid,tree,place.cwd));
}));

for(const[name,packages,change,key]of[["the observation comes home beside the pack",["semio-a"],{},null],["an incomplete report costs the observation, not the pack",["semio-a"],{ran:false},"buildScript"],["two components come home without one",["semio-a","semio-c"],{},"single"]]as const)test(`a whole job: ${name}`,()=>scratch(async root=>{
 const{tree,laid,place}=carry(join(root,"worker"),change),job=carriedToolJobV1({values:{...values,packages:packages.join(",")},tree,words:carriedCargoArgumentsV1({...values,packages:packages.join(",")},tree),repo:"/r/repo"})!,plan=JSON.parse(job.argv[2]!)as CarriedToolPlanV1,err:string[]=[],said="e".repeat(64),other=join(root,"semio_c.wasm");
 put(join(tree,pack.workspace!,"Cargo.toml"),"[workspace]\n");put(join(tree,pack.script!),"");put(other,"built semio-c");
 const extra=packages.length===1?"":`${JSON.stringify({reason:"compiler-artifact",package_id:"path+file:///r/c#semio-c@0.1.0",target:{name:"semio_c",kind:["cdylib"]},filenames:[other]})}\n`;
 const exitCode=await runCarriedToolV1(plan,{signal,out:()=>{},err:chunk=>{err.push(chunk.toString("utf8"));},place,find:()=>"/t/wasm-opt",start:async(argv,at)=>{
  if(argv[0]===plan.repo&&!argv.includes("--bin"))at.out(Buffer.from(extra+laid.messages));
  else if(argv[0]===plan.repo)at.out(Buffer.from(`${JSON.stringify({reason:"compiler-artifact",target:{name:pack.binary},executable:"/t/transpile"})}\n`));
  else{writeFileSync(join(at.cwd,pack.files[0]!.name),"archive");at.out(Buffer.from(`packed sha256:${said}\n`));}
  return 0;
 }});
 const report=job.result()!;
 expect(exitCode,err.join("")).toBe(0);expect(()=>job.demand()).not.toThrow();
 expect(job.files().map(file=>file.path)).toEqual([...packages.map(part=>`${part}/component-pack.tar.gz`),...key===null?["semio-a/component-provenance.json"]:[]]);
 if(key===null){const value=JSON.parse(readFileSync(job.files()[1]!.source,"utf8"))as CarriedObservationV1,{seconds:_,...read}=report.components[0]!.component!;expect(value.component).toEqual(read);expect(report.components[0]!.unobserved).toBeUndefined();}
 else for(const row of report.components){
  expect(row.unobserved).toEqual(carriedToolTextV1(key,key==="single"?{count:2}:{package:`path+file://${join(tree,"lib","b")}#semio-b@0.1.0`}));
  expect(row.unobserved!.en).not.toBe(row.unobserved!.de);
  for(const language of["en","de"]as const)expect(err.join("")).toContain(carriedToolTextV1("unobserved",{package:row.package,detail:row.unobserved![language]})[language]);
 }
 expect(existsSync(carriedToolPathsV1(plan.work).provenance)).toBe(false);
}));

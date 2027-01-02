import{spawn}from"node:child_process";
import{createHash}from"node:crypto";
import{createReadStream,existsSync}from"node:fs";
import{copyFile,mkdir,rename,rm,stat,writeFile}from"node:fs/promises";
import{constants as system}from"node:os";
import{basename,join}from"node:path";
import{cargoWasmArtifactsV1}from"../../../📦️artifacts/🟦️.ts";
import{carriedCargoArgumentsV1}from"../../🟦️.ts";
import{defaultCommandToolFindersV1}from"../../../../🧰️command/🛠️worker-tools/🟦️.ts";
import{carriedToolArgumentsV1,carriedToolDigestV1,carriedToolFilesProblemV1,carriedToolPathsV1,carriedToolProgramV1,carriedToolStepTextV1,carriedToolTextV1,carriedToolV1,type CarriedToolComponentV1,type CarriedToolFailureV1,type CarriedToolPlanV1,type CarriedToolReportV1,type CarriedToolStepV1}from"../🟦️.ts";
import{observeCarriedComponentV1,type CarriedPlaceV1}from"../🔭️observation/🟦️.ts";

/** ▶️ Runs one command without a shell and answers its exit status. */
export type CarriedToolStartV1=(argv:readonly string[],at:Readonly<{cwd:string;signal:AbortSignal;out:(chunk:Buffer)=>void;err:(chunk:Buffer)=>void}>)=>Promise<number>;

/** 🔭️ Finds a program this machine has installed at its pin, `undefined` when it has none. */
export type CarriedToolFindV1=(name:string)=>string|undefined|Promise<string|undefined>;

/** 🏃️ The processes of this machine: children of the runner in its process group, so the worker's time budget, cancellation and memory measure cover them. */
export const CARRIED_TOOL_START_V1:CarriedToolStartV1=(argv,at)=>new Promise(done=>{
 const child=spawn(argv[0]!,argv.slice(1),{cwd:at.cwd,stdio:["ignore","pipe","pipe"],windowsHide:true,signal:at.signal});
 child.stdout!.on("data",at.out);child.stderr!.on("data",at.err);
 child.on("error",error=>{at.err(Buffer.from(`${error.message}\n`));if(child.pid===undefined)done(127);});
 child.on("close",(code,received)=>done(code??128+(system.signals[received as NodeJS.Signals]??0)));
});

class StepFailureV1 extends Error{
 readonly step:CarriedToolStepV1;readonly detail:Readonly<{en:string;de:string}>;readonly exitCode:number;
 constructor(step:CarriedToolStepV1,detail:Readonly<{en:string;de:string}>,exitCode=1){super(detail.en);this.step=step;this.detail=detail;this.exitCode=exitCode;}
}

const hashOf=async(path:string):Promise<string>=>{const hash=createHash("sha256");for await(const chunk of createReadStream(path))hash.update(chunk as Buffer);return hash.digest("hex");};

type OpenV1<T>={-readonly[K in keyof T]:T[K]};

/** 🔗️ Runs one job with a tool: one build of all named components (its output passes through), a copy of the one `.wasm` of each out of the build lane, the native build of the tool from the same tree, then for each component the tool in an empty folder and its files moved to their plain names below the package. A row with a script runs that script of the sent tree with this runtime and gives it the program built, if it names one, the installed programs and a folder for its work, which is gone afterwards; what is not installed or not sent ends the job before anything is built. A failed source or tool build ends the job; a component that fails leaves the others alone. A row with an observation also has the compile of a job with exactly one component observed while its lane stands; when that is not possible, the record and the output say why and the job goes on. The record is written again after each component, so the work folder always tells what was finished. The exit status is that of the first failure, 0 without one.
 * @see ../🧪️tests/🟦️.test.ts */
export async function runCarriedToolV1(plan:CarriedToolPlanV1,io:Readonly<{signal:AbortSignal;out:(chunk:Buffer)=>void;err:(chunk:Buffer)=>void;start?:CarriedToolStartV1;find?:CarriedToolFindV1;place?:CarriedPlaceV1}>):Promise<number>{
 const tool=carriedToolV1(plan.tool)!,paths=carriedToolPathsV1(plan.work),start=io.start??CARRIED_TOOL_START_V1,find=io.find??((name:string)=>defaultCommandToolFindersV1(process.cwd(),process.env)[name]?.()),{signal}=io;
 const components=plan.component.packages.map((name):OpenV1<CarriedToolComponentV1>=>({package:name})),record:OpenV1<CarriedToolReportV1>={version:1,tool:tool.id,components};
 let at:CarriedToolStepV1="source",code=0;
 const save=async():Promise<void>=>{await writeFile(`${paths.report}.new`,JSON.stringify(record));await rename(`${paths.report}.new`,paths.report);};
 const say=(step:CarriedToolStepV1,name=""):void=>{at=step;io.err(Buffer.from(`[carried tool] ${step}${name===""?"":` ${name}`}\n`));};
 const run=async(step:CarriedToolStepV1,argv:readonly string[],cwd:string,name?:string,out?:(chunk:Buffer)=>void):Promise<Readonly<{code:number;text:string}>>=>{
  signal.throwIfAborted();say(step,name);
  const held:Buffer[]=[];
  const ended=await start(argv,{cwd,signal,out:chunk=>{held.push(chunk);out?.(chunk);},err:io.err});
  signal.throwIfAborted();
  return{code:ended,text:Buffer.concat(held).toString("utf8")};
 };
 const demand=(step:CarriedToolStepV1,ended:Readonly<{code:number;text:string}>):string=>{
  if(ended.code!==0)throw new StepFailureV1(step,carriedToolTextV1("exit",{code:ended.code}),ended.code);
  return ended.text;
 };
 const failure=(error:unknown,name=""):CarriedToolFailureV1=>{
  const plain=String((error as Error)?.message??error),failed=error instanceof StepFailureV1?error:new StepFailureV1(at,{en:plain,de:plain}),said=carriedToolStepTextV1(failed.step,failed.detail);
  io.err(Buffer.from(`[carried tool] ${name===""?"":`${name}: `}${said.en} / ${said.de}\n`));
  return{step:failed.step,exitCode:failed.exitCode,...failed.detail};
 };
 const each=async(rows:readonly OpenV1<CarriedToolComponentV1>[],work:(row:OpenV1<CarriedToolComponentV1>)=>Promise<void>):Promise<void>=>{
  for(const row of rows){
   try{await work(row);}catch(error){signal.throwIfAborted();row.failure=failure(error,row.package);}
   await save();
  }
 };
 try{
  await mkdir(paths.components,{recursive:true});
  const own=tool.workspace;
  if(own!==undefined&&!existsSync(join(plan.tree,own,"Cargo.toml")))throw new StepFailureV1("source",carriedToolTextV1("manifest",{path:own==="."?"Cargo.toml":`${own}/Cargo.toml`}));
  const script=tool.script===undefined?undefined:join(plan.tree,tool.script),installed:Record<string,string>={};
  if(script!==undefined&&!existsSync(script))throw new StepFailureV1("source",carriedToolTextV1("manifest",{path:tool.script!}));
  for(const name of tool.installed??[]){const path=await find(name);if(path===undefined)throw new StepFailureV1("source",carriedToolTextV1("installed",{name}));installed[name]=path;}
  const began=Date.now(),built=await run("component-build",[plan.repo,...plan.component.words],process.cwd(),undefined,io.out);
  code=built.code;
  await each(components,async row=>{
   at="component-artifact";
   const found=cargoWasmArtifactsV1(built.text,[row.package],plan.component.target,plan.component.configuration);
   if(found.length===0)demand("component-build",built);
   if(found.length!==1)throw new StepFailureV1("component-artifact",carriedToolTextV1("artifacts",{package:row.package,count:found.length}));
   const facts=await stat(found[0]!.source);
   await copyFile(found[0]!.source,paths.component(row.package));
   row.component={name:basename(found[0]!.source),sha256:await hashOf(paths.component(row.package)),bytes:facts.size,seconds:Math.max(0,Math.round((facts.mtimeMs-began)/1000))};
  });
  const ready=components.filter(row=>row.component!==undefined);
  if(tool.observation!==undefined)for(const row of ready){
   io.err(Buffer.from(`[carried tool] component-provenance ${row.package}\n`));
   const reason=components.length>1?carriedToolTextV1("single",{count:components.length}):built.code!==0?carriedToolTextV1("exit",{code:built.code}):await observeCarriedComponentV1({plan,component:row.component!,messages:built.text,limits:tool.observation,signal,...io.place===undefined?{}:{place:io.place}});
   signal.throwIfAborted();
   if(reason===undefined)continue;
   row.unobserved=reason;
   const said=carriedToolTextV1("unobserved",{package:row.package,detail:reason.en}).en,sagt=carriedToolTextV1("unobserved",{package:row.package,detail:reason.de}).de;
   io.err(Buffer.from(`[carried tool] ${said} / ${sagt}\n`));
  }
  await save();
  if(ready.length>0){
   let program:string|undefined;
   if(own!==undefined){
    const words=carriedCargoArgumentsV1({action:"build",configuration:tool.configuration,parallelism:tool.parallelism,packages:tool.package,workspace:[own]},plan.tree);
    program=carriedToolProgramV1(demand("tool-build",await run("tool-build",[plan.repo,...words,"--bin",tool.binary!],process.cwd())),tool);
    if(program===undefined)throw new StepFailureV1("tool-build",carriedToolTextV1("binary",{binary:tool.binary!}));
   }
   await each(ready,async row=>{
    for(const folder of[paths.output,paths.scratch]){await rm(folder,{recursive:true,force:true});await mkdir(folder,{recursive:true});}
    const filled={...installed,artifact:paths.component(row.package),output:paths.output,work:paths.scratch,...program===undefined?{}:{program}};
    const digest=carriedToolDigestV1(demand("tool-run",await run("tool-run",[...script===undefined?[program!]:[process.execPath,script],...carriedToolArgumentsV1(tool,filled)],paths.output,row.package,io.out)),tool);
    if(digest!==undefined)row.digest=digest;
    at="tool-files";
    const problem=carriedToolFilesProblemV1(paths.output,tool,"name");
    if(problem!==undefined)throw new StepFailureV1("tool-files",problem);
    await mkdir(paths.returned(row.package),{recursive:true});
    for(const file of tool.files)await rename(join(paths.output,file.name),join(paths.returned(row.package),file.as));
   });
  }
  return components.find(row=>row.failure!==undefined)?.failure?.exitCode??code;
 }catch(error){
  if(signal.aborted)return 130;
  record.failure=failure(error);
  return record.failure.exitCode;
 }finally{
  for(const folder of[paths.components,paths.scratch,paths.provenance])await rm(folder,{recursive:true,force:true});
  await save();
 }
}

if(import.meta.main){
 const stop=new AbortController();
 process.exitCode=await runCarriedToolV1(JSON.parse(process.argv[2]!)as CarriedToolPlanV1,{signal:stop.signal,out:chunk=>{process.stdout.write(chunk);},err:chunk=>{process.stderr.write(chunk);}});
}

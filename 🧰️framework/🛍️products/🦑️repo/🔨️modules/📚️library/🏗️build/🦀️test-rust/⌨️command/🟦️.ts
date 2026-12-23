import {spawn} from "node:child_process";
import {mkdirSync,readdirSync,readFileSync,rmSync,statSync,writeFileSync} from "node:fs";
import {isAbsolute,join,relative} from "node:path";
import {createInterface} from "node:readline";
import {TEST_RUST_POLICY_V1,testRustArgumentsV1,testRustDeclaredCratesV1,testRustFileWorkspaceV1,testRustGroupV1,testRustIsFileV1,testRustListArgumentsV1,testRustListingV1,testRustPackagesV1,testRustPartsV1,testRustQueryKindV1,testRustResolveV1,testRustSelectionV1,testRustTargetV1,testRustTextV1,testRustVerdictsV1,testRustWorkspaceKeyV1,testRustWorkspacesV1,type TestRustLanguageV1,type TestRustPartV1,type TestRustPolicyV1,type TestRustTargetV1,type TestRustVerdictV1} from "../🟦️.ts";
import {cargoEnvironmentStampV1,cargoRuntimeInputsV1,runScheduledInvocationV1} from "../../🧭️invocation/🗓️schedule/🟦️.ts";
import {cargoFingerprintInWorkerV1} from "../../🧭️invocation/🗓️schedule/🦀️fingerprint/🟦️.ts";
import {schedulerDirectoryV1} from "../../🗓️scheduler/💾️store/🟦️.ts";
import {SCHEDULED_JOB_V1} from "../../🗓️scheduler/🎟️ticket/🟦️.ts";
import {resolveLanguageV1} from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import {firstFailureTextV1,firstFailureV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/📜️run-record/🟦️.ts";
import {writeDiagnosticLineV1,writeResultLineV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/📤️output/🟦️.ts";
import {healthNativeEntryV1} from "../../🏥️compile-health/🏠️environment/🟦️.ts";
import {nativeCargoEnvironmentV1} from "../../../../../../../🔨️modules/🏃️process/🧪️testing/🦀️cargo/🛤️native/🟦️.ts";

/** 🧾️ The options of one call: the test paths, `--no-merge` (run alone, never merged with other requests) and `--json`. */
export type TestRustOptionsV1=Readonly<{paths:readonly string[];merge:boolean;json:boolean}>;
/** 🪛️ What the command needs from its process; tests replace the child run and the scheduler. */
export type TestRustPortsV1=Readonly<{
 run?:(args:readonly string[],root:string,environment:NodeJS.ProcessEnv,signal:AbortSignal,line:(line:string)=>void)=>Promise<number>;
 schedule?:typeof runScheduledInvocationV1;
 fingerprint?:typeof cargoFingerprintInWorkerV1;
 notice?:(line:string)=>void;
 packages?:(root:string,environment:NodeJS.ProcessEnv,signal:AbortSignal,paths:readonly string[])=>Promise<ReturnType<typeof testRustPackagesV1>>;
 signal?:AbortSignal;
 policy?:TestRustPolicyV1;
}>;

/** 🧾️ Reads the command line: paths, `--no-merge`, `--json`; the language options are the door's. */
export function testRustOptionsV1(args:readonly string[]):TestRustOptionsV1{
 const rest=args[0]==="test-rust"?args.slice(1):args,paths:string[]=[];let merge=true,json=false,literal=false;
 for(let index=0;index<rest.length;index++){
  const arg=rest[index]!;
  if(literal||!arg.startsWith("-")){paths.push(arg);continue;}
  if(arg==="--"){literal=true;continue;}
  if(arg==="--no-merge"){merge=false;continue;}
  if(arg==="--json"){json=true;continue;}
  if(arg==="--language"||arg==="--language"){index++;continue;}
  if(arg.startsWith("--language=")||arg.startsWith("--language="))continue;
  throw Error(testRustTextV1("en","usage")+"\n"+testRustTextV1("de","usage"));
 }
 if(paths.length===0)throw Error(testRustTextV1("en","usage")+"\n"+testRustTextV1("de","usage"));
 return Object.freeze({paths:Object.freeze(paths),merge,json});
}

/** ⚖️ The verdict of one request from the verdicts of its parts. */
export function testRustRequestVerdictV1(verdicts:readonly TestRustVerdictV1[]):TestRustVerdictV1{
 return verdicts.includes("failed")?"failed":verdicts.includes("split")?"split":"ok";
}

/** 🎟️ The environment of a Cargo child of a test-rust ticket: the ticket holds a scheduler slot but no capacity grant, so the child must not claim the ticket job (the capacity gate refuses a scheduled job without a grant to borrow) and books its own capacity like the plain Cargo route. */
export function ungranted(environment:NodeJS.ProcessEnv):NodeJS.ProcessEnv{const{[SCHEDULED_JOB_V1]:_job,...rest}=environment;return rest;}

/** 🏃️ The executable of the nested `repo` calls of one request: an explicit `SEMIO_REPO_BINARY`, else the native public entry of the installation, else `repo`; never the portable bootstrap launcher, which serves every command through the TypeScript door and refuses `cargo` (`command.cargo-native-only`). */
export function testRustProgramV1(environment:NodeJS.ProcessEnv,entry:(environment:NodeJS.ProcessEnv)=>string|undefined=healthNativeEntryV1):string{
 const explicit=environment.SEMIO_REPO_BINARY;
 return explicit!==undefined&&explicit!==""?explicit:entry(environment)??"repo";
}

/** 🏃️ Runs one `repo` command line in the checkout as a fresh public caller (the native entry, no inherited script or snapshot variables, the Cargo contract pinned, see `nativeCargoEnvironmentV1`: an inherited snapshot or the bootstrap launcher makes the Cargo ingress refuse with "Cargo runs only through the native repo binary") and hands every output line on; resolves with its exit code, stops it on abort. */
export async function runRepoV1(args:readonly string[],root:string,environment:NodeJS.ProcessEnv,signal:AbortSignal,line:(line:string)=>void,diagnostic=line,spawnChild:typeof spawn=spawn,entry?:(environment:NodeJS.ProcessEnv)=>string|undefined):Promise<number>{
 const program=testRustProgramV1(environment,entry);
 signal.throwIfAborted();
 const child=spawnChild(program,[...args],{cwd:root,env:{...nativeCargoEnvironmentV1(environment,{},root),SEMIO_REPO_BINARY:program},stdio:["ignore","pipe","pipe"]}),stop=()=>child.kill("SIGINT");
 signal.addEventListener("abort",stop,{once:true});
 const read=(stream:NodeJS.ReadableStream,receive:(line:string)=>void)=>new Promise<void>(resolve=>{const lines=createInterface({input:stream,crlfDelay:Infinity});lines.on("line",receive);lines.on("close",resolve);});
 try{
  const [code]=await Promise.all([new Promise<number>((resolve,reject)=>{child.on("error",reject);child.on("close",(exit,killed)=>resolve(exit??(killed?130:1)));}),read(child.stdout!,line),read(child.stderr!,diagnostic)]);
  return code;
 }finally{signal.removeEventListener("abort",stop);}
}

const mergedDirectoryV1=(environment:NodeJS.ProcessEnv,rules:TestRustPolicyV1,job:string)=>join(schedulerDirectoryV1(environment),rules.merged.directory,job);
const sweepV1=(environment:NodeJS.ProcessEnv,rules:TestRustPolicyV1):void=>{
 const parent=join(schedulerDirectoryV1(environment),rules.merged.directory),cutoff=Date.now()-rules.merged.retainMinutes*60000;
 try{for(const entry of readdirSync(parent))try{if(statSync(join(parent,entry)).mtimeMs<cutoff)rmSync(join(parent,entry),{recursive:true,force:true});}catch{}}catch{}
};

/** 🦀️ `repo test-rust <crate>::<module>::<test>...`: resolves the smallest selection (package, library or integration test target, exact filter), queues it in the host scheduler with its merge group, and either runs the one `repo cargo … test` invocation that serves every request merged into its job (writing each other request's lines and verdict for it) or receives the verdict and lines of the merged run it joined. A request the merged run did not decide runs again alone. Exit 0 when every test passed, 1 otherwise, 130 when cancelled.
 * @see ../🟦️.ts */
export async function runTestRustCliV1(root:string,args:readonly string[],environment:NodeJS.ProcessEnv,write:(line:string)=>void=writeResultLineV1,ports:TestRustPortsV1={}):Promise<number>{
 const language=resolveLanguageV1(["en","de"] as const,args,environment).language as TestRustLanguageV1,notice=ports.notice??writeDiagnosticLineV1,rules=ports.policy??TEST_RUST_POLICY_V1;
 let options:TestRustOptionsV1;
 try{options=testRustOptionsV1(args);}catch(error){notice((error as Error).message);return 2;}
 const controller=new AbortController(),signal=ports.signal?AbortSignal.any([ports.signal,controller.signal]):controller.signal,interrupt=()=>controller.abort();
 process.on("SIGINT",interrupt);process.on("SIGTERM",interrupt);
 let paths:readonly string[]=options.paths.map(path=>testRustIsFileV1(path)&&!isAbsolute(path)?join(root,path).replaceAll("\\","/"):path);
 let ownVerdict:TestRustVerdictV1|undefined,ownLines:readonly string[]=[];
 const reportFailure=():void=>{const found=firstFailureTextV1(firstFailureV1(ownLines),language);if(found!==undefined)notice(found);};
 let selection:{packages:string[];target:TestRustTargetV1}|undefined;
 try{
  signal.throwIfAborted();
  const describe=async(manifest?:string):Promise<ReturnType<typeof testRustPackagesV1>>=>{
   const lines:string[]=[];
   const exit=await runRepoV1(manifest===undefined?rules.discovery:[...rules.discovery,rules.manifestArgument,manifest],root,environment,signal,line=>lines.push(line),notice);
   signal.throwIfAborted();
   if(exit!==0)throw Error(testRustTextV1(language,"discoveryFailed"));
   return testRustPackagesV1(JSON.parse(lines.join("\n")),manifest);
  };
  const readText=(directory:string):string|undefined=>{try{return readFileSync(join(root,directory,"Cargo.toml"),"utf8");}catch{return undefined;}};
  const readPackages=async():Promise<ReturnType<typeof testRustPackagesV1>>=>{
   const childDirectories=(directory:string):readonly string[]=>{try{return readdirSync(join(root,directory),{withFileTypes:true}).filter(entry=>entry.isDirectory()).map(entry=>entry.name).sort();}catch{return[];}};
   const base=await describe(),declared=testRustDeclaredCratesV1(readText(""),readText,childDirectories,rules);
   const files=paths.filter(testRustIsFileV1).map(file=>testRustFileWorkspaceV1(relative(root,file).replaceAll("\\","/").replace(/\/$/u,"")+(file.endsWith(".rs")?"":"/"+rules.rootManifest),readText,declared,rules)).filter(manifest=>manifest!==rules.rootManifest);
   const nested=[...new Set([...testRustWorkspacesV1(declared,base,options.paths,rules),...files])].sort();
   const more:(ReturnType<typeof testRustPackagesV1>[number])[]=[];for(const manifest of nested)more.push(...await describe(manifest));
   return [...base,...more];
  };
  const packages=await (ports.packages?.(root,environment,signal,options.paths)??readPackages());
  signal.throwIfAborted();
  if(paths.some(path=>testRustQueryKindV1(path,packages)!=="qualified")){
   const lines:string[]=[],listed=await (ports.run??runRepoV1)(testRustListArgumentsV1(paths,packages,rules),root,environment,signal,line=>lines.push(line),notice);
   signal.throwIfAborted();
   if(listed!==0)throw Error(testRustTextV1(language,"discoveryFailed"));
   const tests=testRustListingV1(lines,packages,rules);
   try{paths=Object.freeze([...new Set(paths.flatMap(path=>testRustResolveV1(path,tests,packages)))]);}
   catch(error){notice((error as Error).message);return 2;}
  }
  let selections,target:TestRustTargetV1;
  try{selections=paths.map(path=>testRustSelectionV1(path,packages));target=testRustTargetV1(selections);}
  catch(error){notice((error as Error).message);return 2;}
  const own=testRustPartsV1(selections),ownArgs=testRustArgumentsV1(target,own,rules),run=ports.run??runRepoV1,child={...environment};
  selection={packages:[...new Set(own.map(part=>part.package))],target};
  notice(testRustTextV1(language,"start",{count:selections.length,packages:selection.packages.join(", "),target:target.kind==="lib"?"--lib":"--test "+target.name}));
  const fingerprint=await (ports.fingerprint??cargoFingerprintInWorkerV1)(root,root,ownArgs,environment,signal);
  const runtimeInputs=options.merge?cargoRuntimeInputsV1(environment):undefined;
  const outcome=await (ports.schedule??runScheduledInvocationV1)({args:["test-rust",...paths],fingerprint,workspace:root,environment:child,signal,write:notice,estimate:rules.estimate,
   ...runtimeInputs!==undefined?{merge:{group:testRustGroupV1(target,root+"\0"+testRustWorkspaceKeyV1(selections,packages,rules),JSON.stringify(cargoEnvironmentStampV1(environment,runtimeInputs)),rules),part:JSON.stringify(own)}}:{},
   work:async context=>{
    const served=Object.entries(context.parts??{}),entries:[string,readonly TestRustPartV1[]][]=served.length>1?served.map(([ticket,part])=>[ticket,JSON.parse(part) as TestRustPartV1[]]):[[context.ticket??"self",own]];
    const all=entries.flatMap(([,parts])=>parts),owners=new Map(packages.map(row=>[row.id,row.package]));
    const judge=async(parts:readonly TestRustPartV1[])=>{
     context.signal.throwIfAborted();
     const lines:string[]=[];
     const exitCode=await run(testRustArgumentsV1(target,parts,rules),root,ungranted(child),context.signal,line=>{lines.push(line);notice(line);});
     context.signal.throwIfAborted();
     return {exitCode,results:testRustVerdictsV1(lines,parts,rules,owners)};
    };
    const initial=await judge(all),judged=[...initial.results],retry=new Map<string,number[]>();
    for(const [index,part] of all.entries()){
     if(judged[index]!.verdict!=="split"||!all.some(other=>other.binary===part.binary&&other.package!==part.package))continue;
     const indices=retry.get(part.package)??[];indices.push(index);retry.set(part.package,indices);
    }
    for(const indices of retry.values()){
     const {results}=await judge(indices.map(index=>all[index]!));
     indices.forEach((index,offset)=>{judged[index]=results[offset]!;});
    }
    let offset=0;
    const verdicts=entries.map(([ticket,parts])=>{const slice=judged.slice(offset,offset+=parts.length);return{ticket,verdict:testRustRequestVerdictV1(slice.map(row=>row.verdict)),lines:slice.flatMap(row=>row.lines),unmatched:slice.flatMap(row=>row.unmatched)};});
    ownLines=verdicts.find(row=>row.ticket===(context.ticket??"self"))?.lines??verdicts[0]?.lines??[];
    if(entries.length===1){
     ownVerdict=verdicts[0]!.verdict;
     const unmatched=verdicts[0]!.unmatched;
     if(ownVerdict==="split"&&unmatched.length===0&&initial.exitCode!==0){
      ownVerdict="failed";
      notice(testRustTextV1(language,"invocationFailed",{exitCode:initial.exitCode}));
     }
     if(ownVerdict!=="ok")throw Error(ownVerdict==="split"?testRustTextV1(language,unmatched.length>0?"unmatched":"notRun",{filters:unmatched.join(", ")}):"test-rust failed");
     return;
    }
    sweepV1(environment,rules);
    const directory=mergedDirectoryV1(environment,rules,context.jobId);mkdirSync(directory,{recursive:true});
    for(const row of verdicts)if(row.ticket!==context.ticket)writeFileSync(join(directory,row.ticket+".log"),[...row.lines,...row.unmatched.length>0?[testRustTextV1(language,"unmatched",{filters:row.unmatched.join(", ")})]:[],testRustTextV1(language,"verdict",{path:row.ticket,verdict:row.verdict})].join("\n")+"\n");
    ownVerdict=verdicts.find(row=>row.ticket===context.ticket)?.verdict;
    return{parts:Object.fromEntries(verdicts.map(row=>[row.ticket,row.verdict]))};
   }});
  if(outcome.shared&&outcome.jobId!==undefined&&outcome.ticket!==undefined){
   const file=join(mergedDirectoryV1(environment,rules,outcome.jobId),outcome.ticket+".log");
   try{notice(testRustTextV1(language,"sharedOutput",{job:outcome.jobId}));ownLines=readFileSync(file,"utf8").trimEnd().split("\n");for(const line of ownLines)notice(line);rmSync(file,{force:true});}catch{}
  }
  const exit=outcome.exit==="ok"?0:outcome.exit==="cancelled"?130:1;
  if(exit===1)reportFailure();
  for(const row of selections)notice(testRustTextV1(language,"verdict",{path:row.path,verdict:exit===0?"ok":outcome.exit}));
  if(options.json)write(JSON.stringify({version:1,paths:paths,...selection,exit:outcome.exit,shared:outcome.shared,...outcome.jobId===undefined?{}:{jobId:outcome.jobId}}));
  return exit;
 }catch(error){
  if(signal.aborted)return 130;
  if(ownVerdict===undefined||ownVerdict==="split")notice((error as Error).message);
  reportFailure();
  for(const path of paths)notice(testRustTextV1(language,"verdict",{path,verdict:ownVerdict??"failed"}));
  if(options.json)write(JSON.stringify({version:1,paths:paths,exit:"failed",shared:false,...selection}));
  return 1;
 }finally{process.off("SIGINT",interrupt);process.off("SIGTERM",interrupt);}
}

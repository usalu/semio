import{isOpaqueSourcePathV1}from"../📥️inputs/👻️opaque-source/🟨️.mjs";
import {buildBooleanOptionV1,planOnlyInvocationV1,buildOptionV1,buildOptionsV1,buildSelectorPatternV1,literalBuildProjectSelectorsV1,selectBuildNamesV1,selectLiteralBuildProjectsV1} from "./📥️options/🟦️.ts";
export {buildBooleanOptionV1,planOnlyInvocationV1,buildOptionV1,buildOptionsV1} from "./📥️options/🟦️.ts";
import {validatePortableTaskArgumentsV1} from "./📥️options/🛂️arguments/🟦️.ts";
import type { BuildGraphV1 } from "../🕸️graph/📋️model/🟦️.ts";
import { watchCallbackV1, watchUsageV1, type BuildWatchChildPortV1 } from "./👁️watch/🟦️.ts";
import { checkScriptInvocation, scriptInvocationBudget, scriptInvocationEnvironment, advanceScriptInvocation, createRequestedIssuedResourceControlV1, requireIssuedResourceControlInvocationV1, type ScriptInvocation } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { runOwnedCommand, captureOwnedCommandV1 } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import { scriptCompilerAdmissionControlV1, compilerAdmissionBudgetV1 } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import cachePolicy from "../../⚡️caching/🔣️policy.json" with { type: "json" };

import {readWorkerSwitchV1} from "../👷️workers/🟦️.ts";
import ownership from "../../🗂️workspaces/🔣️policy.json" with { type: "json" };
import { openWatchSetV1, watchLayoutV1 } from "../../../../../../🔨️modules/📁️filesystem/👁️watch-policy/🌳️roots/🟦️.ts";
import { processWatchCanaryV1 } from "../💓️watch-liveness/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import { GlobV1 } from "../../../../../../📦️packages/🟦️typescript/⚙️runtime/🌐️glob/🟦️.ts";

/** 📋️ These commands plan from the admitted graph without installing task dependencies. */
export function repositoryTaskPlanOnlyV1(tool:string,args:readonly string[]):boolean {
  const supported=args[0]==="exec"||tool==="semio"&&["run","run-many","affected"].includes(args[0]??"");
  return supported&&planOnlyInvocationV1(args);
}

/** 🧵️ Matches project selectors using literal text and portable wildcards. */
export function buildPatternV1(pattern:string,value:string):boolean { return buildSelectorPatternV1(pattern,value); }

/** 🎯️ Selects projects by identity, root or declared tag. */
export function selectBuildProjectsV1(graph:BuildGraphV1,patterns:readonly string[]=[],exclude:readonly string[]=[]):string[] {
  if(literalBuildProjectSelectorsV1(patterns,exclude))return selectLiteralBuildProjectsV1(Object.entries(graph.projects).map(([name,project])=>({name,root:project.root})),patterns,exclude);
  return selectBuildNamesV1(Object.entries(graph.projects).map(([name,project])=>({name,root:project.root,tags:project.tags as string[]??[]})),patterns,exclude);
}

/** 🧬️ The roots of the projects that tasks run and of every project they transitively depend on (edges `source -> target` of the graph), sorted: what a task closure needs installed. @see ../🚀️bootstrap/🟦️.ts */
export function buildTaskClosureRootsV1(graph:BuildGraphV1,tasks:readonly string[]):string[] {
  const edges=new Map<string,string[]>();for(const edge of graph.dependencies)edges.set(edge.source,[...edges.get(edge.source)??[],edge.target]);
  const seen=new Set<string>(),stack=tasks.map(task=>task.split(":")[0]!);
  while(stack.length){const name=stack.pop()!;if(seen.has(name))continue;seen.add(name);stack.push(...edges.get(name)??[]);}
  return [...seen].flatMap(name=>graph.projects[name]===undefined?[]:[graph.projects[name]!.root]).sort();
}

/** 🐚️ Quotes literal command arguments for the platform shell. */
function shellArgument(value:string):string { return process.platform==="win32"?'"'+value.replaceAll('"','""')+'"':"'"+value.replaceAll("'","'\\''")+"'"; }

/** 🧾️ Plans the git queries that define the changed-file set every build tool shares for `affected`. */
export function buildChangedFilesCommandsV1(head:readonly string[],observed?:{revisions:readonly string[];untracked:boolean}):readonly (readonly string[])[] {
  const commands:string[][]=[];
  let query=observed;
  if(!query){
    const base=buildOptionV1(head,"base")??"HEAD",end=buildOptionV1(head,"head"),uncommitted=buildBooleanOptionV1(head,"uncommitted")??false,untracked=buildBooleanOptionV1(head,"untracked")??false;
    query={revisions:untracked&&!uncommitted?[]:[uncommitted?"HEAD":base,...(end&&!uncommitted?[end]:[])],untracked:untracked||!uncommitted&&!end};
  }
  if(query.revisions.length)commands.push(["-c","core.fsmonitor=false","diff","--no-renames","--name-only","-z",...query.revisions]);
  if(query.untracked)commands.push(["-c","core.fsmonitor=false","ls-files","--others","--exclude-standard","-z"]);
  return commands;
}

/** 📥️ Reads explicit changes or captures Git's changes through the original build invocation. */
export async function buildAffectedFilesV1(root:string,head:readonly string[],invocation:ScriptInvocation,control?:ResourceLeaseControl):Promise<readonly string[]> {
  const files=buildOptionsV1(head,["files"]).flatMap(value=>value.split(",").filter(Boolean));
  if(files.length||(buildBooleanOptionV1(head,"all")??false))return files;
  const query=control?await (await import("../🕸️graph/🔍️projection/📡️worker/🟦️.ts")).nativeAffectedGitQueryV1(root,head.slice(1),invocation,control):undefined;
  const capture=scriptCompilerAdmissionControlV1(invocation,"build:affected-files",30_000);
  const results=await Promise.all(buildChangedFilesCommandsV1(head,query).map(command=>captureOwnedCommandV1("git",command,root,{control:capture})));
  return [...new Set(results.flatMap(output=>output.split("\0").filter(Boolean)))];
}

/** 🧭️ Maps changed files to the projects they touch directly (the deepest owning root, projects whose target inputs name a changed `{workspaceRoot}/…` file with named inputs expanded, and every project when `nx.json` changes) and keeps one or more touching files per project; the one rule every build tool shares before it closes over dependents. */
export function affectedTouchesV1(graph:BuildGraphV1,files:readonly string[]):Map<string,string[]> {
  const names=Object.keys(graph.projects),owners=[...names].sort((a,b)=>graph.projects[b]!.root.length-graph.projects[a]!.root.length||(a<b?-1:1)),touches=new Map<string,string[]>(),prefix="{workspaceRoot}/";
  const touch=(name:string,file:string)=>{const row=touches.get(name);if(!row)touches.set(name,[file]);else if(!row.includes(file))row.push(file);};
  if(files.includes("nx.json"))for(const name of names)touch(name,"nx.json");
  else if(files.length){
    for(const file of files){const owner=owners.find(name=>graph.projects[name]!.root==="."||file.startsWith(graph.projects[name]!.root+"/"));if(owner)touch(owner,file);}
    const extract=(inputs:readonly unknown[],named:Record<string,readonly unknown[]>,seen:ReadonlySet<string>):string[]=>inputs.flatMap(input=>typeof input==="string"?Object.hasOwn(named,input)?seen.has(input)?[]:extract(named[input]!,named,new Set(seen).add(input)):input.startsWith(prefix)?[input.slice(prefix.length)]:[]:typeof input==="object"&&input!==null&&typeof (input as {fileset?:unknown}).fileset==="string"&&(input as {fileset:string}).fileset.startsWith(prefix)?[(input as {fileset:string}).fileset.slice(prefix.length)]:[]),matchers=new Map<string,(file:string)=>boolean>();
    const matcher=(pattern:string)=>{let known=matchers.get(pattern);if(!known){if(/[?*+@!]\(/u.test(pattern))known=()=>true;else{const glob=new GlobV1(pattern);known=(file:string)=>glob.match(file);}matchers.set(pattern,known);}return known;};
    for(const name of names){
      if(touches.has(name))continue;
      const named={...graph.namedInputs,...graph.projects[name]!.namedInputs} as Record<string,readonly unknown[]>,patterns=new Set(Object.values(graph.projects[name]!.targets).flatMap(target=>target.inputs?extract(target.inputs,named,new Set()):[]));
      const hit=files.find(file=>[...patterns].some(pattern=>matcher(pattern)(file)));
      if(hit!==undefined)touch(name,hit);
    }
  }
  return touches;
}

/** 🔨️ Closes the projects touched by changed files over their dependents, as Nx's affected does; the neutral answer every build tool must reproduce. */
export function affectedBuildProjectsV1(graph:BuildGraphV1,files:readonly string[]):string[] {
  const affected=new Set(affectedTouchesV1(graph,files).keys());
  let changed=true;while(changed){changed=false;for(const edge of graph.dependencies)if(affected.has(edge.target)&&!affected.has(edge.source)&&graph.projects[edge.source]){affected.add(edge.source);changed=true;}}
  return [...affected].sort();
}

/** 🚧️ The error of a task that names no project or target: a project the graph withholds says why (the source that does not parse, or the projects it waits for) in the language of the caller instead of claiming that the task does not exist. */
export async function unknownBuildTaskV1(graph:BuildGraphV1,project:string,task:string):Promise<Error> {
  const withheld=graph.unavailable?.find(row=>row.project===project);
  if(!withheld)return Error(`Unknown build task: ${task}`);
  const{describeUnavailableProjectV1}=await import("../🕸️graph/🕰️generations/🔌️load/🟨️.mjs"),{resolveLanguageV1}=await import("../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts"),{CATALOG_LANGUAGES_V1}=await import("../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📖️catalog/🟦️.ts");
  return Error(describeUnavailableProjectV1(withheld as never,resolveLanguageV1(CATALOG_LANGUAGES_V1,[],process.env).language));
}

/** 🧰️ Validates portable job and worker options for execution and planning. */
export function buildDispatchOptionsV1(head:readonly string[]):{parallel:number|undefined;workers:boolean|undefined}{
  const parallelValue=buildOptionV1(head,"parallel")??process.env.SEMIO_BUILD_PARALLEL,parallel=parallelValue===undefined?undefined:Number(parallelValue);
  if(parallel!==undefined&&(!Number.isSafeInteger(parallel)||parallel<1))throw Error("Build parallelism must be a positive integer");
  const workers=readWorkerSwitchV1(process.env.SEMIO_BUILD_WORKERS);
  return {parallel,workers};
}

/** 🎛️ Resolves execution controls independently of which planner selects the tasks. */
export function buildExecutionOptionsV1(head:readonly string[]) {
  const {parallel,workers}=buildDispatchOptionsV1(head);
  const outputStyle=(buildOptionV1(head,"output")??buildOptionV1(head,"output-style")) as "stream"|"stream-without-prefixes"|"static"|undefined;
  return {bail:buildBooleanOptionV1(head,"bail")??false,verbose:buildBooleanOptionV1(head,"verbose")??process.env.SEMIO_BUILD_VERBOSE==="true",outputStyle,
    ...(parallel?{parallel}:{}),...(workers===undefined?{}:{workers}),skipCache:buildBooleanOptionV1(head,"skip-cache")??false,
    skipRemoteCache:buildBooleanOptionV1(head,"skip-remote-cache")??false,excludeDependencies:buildBooleanOptionV1(head,["exclude-dependencies","exclude-task-dependencies"])??false};
}

/** 🧮️ Resolves portable execution selections and forwards literal task arguments. */
export async function selectBuildTasksV1(root:string,graph:BuildGraphV1,args:readonly string[],invocation:ScriptInvocation,affectedProjects:(files:readonly string[])=>Promise<readonly string[]>|readonly string[]=files=>affectedBuildProjectsV1(graph,files),readAffectedFiles:()=>Promise<readonly string[]>=()=>buildAffectedFilesV1(root,args,invocation),control?:ResourceLeaseControl):Promise<{tasks:string[];args:string[];exec?:readonly string[];parallel?:number;workers?:boolean;skipCache:boolean;skipRemoteCache:boolean;excludeDependencies:boolean;bail:boolean;verbose:boolean;outputStyle?:"stream"|"stream-without-prefixes"|"static"}> {
  checkScriptInvocation(invocation);
  const boundary=args.indexOf("--"),head=args.slice(0,boundary<0?undefined:boundary),forwarded=boundary<0?[]:args.slice(boundary+1),operation=head[0];
  const enabled=(names:string[])=>buildBooleanOptionV1(head,names.map(name=>name.slice(2)))??false;
  if(operation==="exec"){
    const native=control&&await (await import("../⚙️operations/🗓️exec-plan/🟦️.ts")).nativeProjectExecArgumentsV1(root,graph,args,false,invocation,control);
    if(native)return {...buildExecutionOptionsV1(head),tasks:[...native.plan.tasks.roots],exec:Object.freeze(native.forwarded),args:[]};
    const {readExecRequestV1}=await import("./🏃️run-many/🟦️.ts");
    const {projects,exclude}=readExecRequestV1(args);
    const tasks=selectBuildProjectsV1(graph,projects,exclude).map(project=>project+":repo-exec");
    return {...buildExecutionOptionsV1(head),tasks,exec:Object.freeze(forwarded),args:[]};
  }
  const configuration=buildOptionV1(head,"configuration","c"),projectOptions=buildOptionsV1(head,["projects","p"]).flatMap(value=>value.split(",").filter(Boolean)),excluded=buildOptionsV1(head,["exclude"]).flatMap(value=>value.split(",").filter(Boolean));
  const targets=buildOptionsV1(head,["targets","target","t"]).flatMap(value=>value.split(",").filter(Boolean));
  const selection=operation==="run-many"&&control&&targets.length
    ?await (await import("../🕸️graph/🔍️projection/📡️worker/🟦️.ts")).nativeRunManySelectionV1(root,graph,{selection:{operation,projects:projectOptions,exclude:excluded,targets,mode:process.env.SEMIO_BUILD_MODE},configuration},invocation,control)
    :undefined;
  let projects=selection===undefined?selectBuildProjectsV1(graph,projectOptions,excluded):[];
  let tasks=selection??[];
  if(operation==="run"){
    const parts=head[1]?.split(":")??[];
    if(parts.length<2||parts.length>3||parts.some(part=>!part))throw Error("Expected repo run project:target[:configuration]");
    const project=graph.projects[parts[0]!];
    if(!project||!project.targets[parts[1]!])throw await unknownBuildTaskV1(graph,parts[0]!,head[1]!);
    if(configuration&&parts[2]&&parts[2]!==configuration)throw Error("Conflicting task configurations");
    const mode=parts[2]??configuration??(process.env.SEMIO_BUILD_MODE&&project.targets[parts[1]!]!.configurations?.[process.env.SEMIO_BUILD_MODE]?process.env.SEMIO_BUILD_MODE:undefined);
    tasks=[parts.slice(0,2).join(":")+(mode?":"+mode:"")];
  }else if((operation==="run-many"||operation==="affected")&&selection===undefined){
    if(operation==="affected"){
      if(!enabled(["--all"])){
        const affected=new Set(await affectedProjects(await readAffectedFiles()));
        projects=projects.filter(project=>affected.has(project));
      }
    }
    for(const pattern of targets)buildPatternV1(pattern,"");
    if(!targets.length)throw Error(`Expected repo ${operation} --targets=<targets>`);
    for(const project of projects)for(const target of Object.keys(graph.projects[project]!.targets).sort())if(targets.some(pattern=>buildPatternV1(pattern,target))){const mode=configuration??(process.env.SEMIO_BUILD_MODE&&graph.projects[project]!.targets[target]!.configurations?.[process.env.SEMIO_BUILD_MODE]?process.env.SEMIO_BUILD_MODE:undefined);tasks.push(project+":"+target+(mode?":"+mode:""));}
  }else if(operation!=="run-many")throw Error(`Unknown repository build command: ${operation??""}`);
  return {...buildExecutionOptionsV1(head),tasks,args:forwarded};
}

/** 🔁️ Watches the checkout and runs the target as an owned public Repo child on each change. */
export function watchBuildTargetV1(root:string,graph:BuildGraphV1,target:string,invocation:ScriptInvocation,phase:ResourceLeaseControl,child:BuildWatchChildPortV1):Promise<void>{
 return watchBuildInvocationV1(root,graph,["watch","--all","--include-global-files","--","repo","run",target,"--output=stream"],invocation,phase,{initial:true,child});
}

/** 📡️ Whether a watched source path belongs to the selection: it lies beneath a selected project root, or global files are included and it lies beneath no project root.
 * @see ./🧪️tests/🔣️.json */
export function watchEventSelectedV1(input:Readonly<{selectedRoots:ReadonlySet<string>;projectRoots:ReadonlySet<string>;includeGlobal:boolean}>,path:string):boolean{
  if(input.selectedRoots.has("."))return true;
  let projectFile=false;
  for(let slash=path.indexOf("/");slash>=0;slash=path.indexOf("/",slash+1)){
    const parent=path.slice(0,slash);
    if(input.selectedRoots.has(parent))return true;
    projectFile||=input.projectRoots.has(parent);
  }
  return input.includeGlobal&&!projectFile;
}

/** 👁️ Watches source events beneath the exact active issued phase through descendant drainage. */
export async function watchBuildInvocationV1(root:string,graph:BuildGraphV1,args:readonly string[],invocation:ScriptInvocation,phaseControl:ResourceLeaseControl,options:{initial?:boolean;readonly child:BuildWatchChildPortV1;readonly openWatch?:(options:Parameters<typeof openWatchSetV1>[0])=>{close:()=>void|Promise<void>}|Promise<{close:()=>void|Promise<void>}>}):Promise<void> {
  requireIssuedResourceControlInvocationV1(phaseControl,invocation);checkResourceLeaseControl(phaseControl);
  const controller=new AbortController(),control=createRequestedIssuedResourceControlV1(phaseControl,0,controller.signal),check=()=>checkResourceLeaseControl(control);
  const boundary=args.indexOf("--"),command=watchCallbackV1(args);
  if(!command)throw Error(watchUsageV1("en"));
  const includeGlobal=buildBooleanOptionV1(args.slice(0,boundary),"include-global-files")===true;
  const {watchBuildChildArgumentsV1,buildWatchChangesEnvironmentV1,watchBuildChangeLimitsV1}=await import("./👁️watch/🟦️.ts");check();const child=watchBuildChildArgumentsV1(root,command);
  if(child){options.child.readOwnedBuildInvocationV1(root,invocation,child);check();}
  const names=selectBuildProjectsV1(graph,buildOptionsV1(args,["projects","p"]).flatMap(value=>value.split(",").filter(Boolean)),buildOptionsV1(args,["exclude"]).flatMap(value=>value.split(",").filter(Boolean))),changed=new Set<string>();
  const selectedRoots=new Set(names.map(name=>graph.projects[name]!.root));
  const projectRoots=includeGlobal?new Set(Object.values(graph.projects).map(project=>project.root).filter(root=>root!==".")):new Set<string>();
  const selectedByRoot=(path:string)=>watchEventSelectedV1({selectedRoots,projectRoots,includeGlobal},path);
  let pending:ReturnType<typeof setTimeout>|undefined,deadline:ReturnType<typeof setTimeout>|undefined,running=Promise.resolve(),busy=false,stopped=false,failure:{error:unknown}|undefined,finish:(()=>void)|undefined;
  const stop=()=>{stopped=true;finish?.();},error=(error:unknown)=>{failure??={error};controller.abort(error);stop();},armDeadline=()=>{const remaining=check();if(remaining!==null)deadline=setTimeout(()=>{try{armDeadline();}catch(fault){error(fault);}},Math.max(1,Math.ceil(remaining)));},progress=async()=>{check();await advanceScriptInvocation(invocation,"build:watch","running");check();};
  const flush=()=>{if(stopped||busy||!changed.size)return;const files=[...changed];changed.clear();busy=true;running=Promise.resolve().then(async()=>{if(stopped)return;check();const changes={files,projects:names};
   if(child){await options.child.runOwnedBuildChildInvocationV1(root,child,invocation,control,changes);check();}
   else{await progress();const milliseconds=compilerAdmissionBudgetV1(control);await runOwnedCommand(command[0]!,command.slice(1),root,"build:watch",scriptInvocationBudget(invocation,milliseconds),{signal:control.signal,env:scriptInvocationEnvironment(invocation,{...process.env,...buildWatchChangesEnvironmentV1(changes)}),onProgress:progress});check();}
  }).catch(error=>{failure??={error};controller.abort(failure.error);stop();}).finally(()=>{busy=false;if(!stopped&&changed.size)pending=setTimeout(flush,200);});};
  check();const watchOptions:Parameters<typeof openWatchSetV1>[0]={root,layout:watchLayoutV1("nx"),onError:error,listener:(_event,filename)=>{
    if(stopped||!filename)return;try{check();}catch(fault){error(fault);return;}const path=filename.toString().replaceAll("\\","/");
    if(isOpaqueSourcePathV1(path)||path.split("/").some(part=>[...cachePolicy.generatedDirectories,".git",".🧬semio","temp"].includes(part)))return;
    if(path.split("/").some((part,index,parts)=>ownership.collections.names.includes(part)&&parts[index-1]!==ownership.collections.moduleMember))return;
    if(!selectedByRoot(path))return;
    if(path.length>watchBuildChangeLimitsV1.path||!changed.has(path)&&changed.size>=watchBuildChangeLimitsV1.files){error(Error("Bounded watch source event set required"));return;}
    changed.add(path);if(pending)clearTimeout(pending);pending=setTimeout(flush,200);
  }};
  const openWatcher=async()=>options.openWatch?await options.openWatch(watchOptions):
    await(await import("./👁️watch/🛰️native/🟦️.ts")).openOwnedNativeBuildWatchV1(watchOptions,invocation,control,{
      selected:[...selectedRoots],projectRoots:[...projectRoots],includeGlobal,
    })??openWatchSetV1(watchOptions);
  let watcher=await openWatcher();
  const unsubscribe=processWatchCanaryV1.subscribe({suspend:()=>watcher.close(),resume:async()=>{
   if(stopped)return;
   try{watcher=await openWatcher();changed.add(".");flush();}catch(fault){error(fault);}
  }});
  try{
   await new Promise<void>(done=>{finish=done;control.signal.addEventListener("abort",stop,{once:true});if(control.signal.aborted)stop();else{armDeadline();if(options.initial){changed.add(".");flush();}}});
  }finally{stopped=true;control.signal.removeEventListener("abort",stop);if(pending)clearTimeout(pending);if(deadline)clearTimeout(deadline);unsubscribe();try{await processWatchCanaryV1.settled();await watcher.close();}catch(fault){failure??={error:fault};controller.abort(fault);}await running;}
  if(failure)throw failure.error;if(!control.signal.aborted)check();
}

/** 🚦️ Refuses unsupported backend flags before publishing or executing any task. */
export function validateBuildTaskArgumentsV1(args:readonly string[]):void {
  if(args[0]==="watch"&&!watchCallbackV1(args))throw Error(watchUsageV1("en"));
  validatePortableTaskArgumentsV1(args,args[0]==="run"?2:1);
  if(args[0]==="affected"&&buildOptionsV1(args,["projects","p"]).length)throw Error("Affected cannot be narrowed with --projects; select the projects with run-many or drop --projects");
}

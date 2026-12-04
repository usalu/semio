import{isOpaqueSourcePathV1}from"../📥️inputs/👻️opaque-source/🟨️.mjs";
import {buildOptionsV1,buildSelectorPatternV1,literalBuildProjectSelectorsV1,selectBuildNamesV1,selectLiteralBuildProjectsV1} from "./📥️options/🟦️.ts";
export {buildOptionsV1} from "./📥️options/🟦️.ts";
import type { BuildGraphV1 } from "../🕸️graph/📋️model/🟦️.ts";
import type { BuildWatchChildPortV1 } from "./👁️watch/🟦️.ts";
import { checkScriptInvocation, scriptInvocationBudget, scriptInvocationEnvironment, advanceScriptInvocation, createRequestedIssuedResourceControlV1, requireIssuedResourceControlInvocationV1, type ScriptInvocation } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { runOwnedCommand, captureOwnedCommandV1 } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import { scriptCompilerAdmissionControlV1, compilerAdmissionBudgetV1 } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import cachePolicy from "../../⚡️caching/🔣️policy.json" with { type: "json" };
import {readWorkerSwitchV1} from "../👷️workers/🟦️.ts";
import ownership from "../../🗂️workspaces/🔣️policy.json" with { type: "json" };
import { openWatchSetV1, watchLayoutV1 } from "../../../../../../🔨️modules/📁️filesystem/👁️watch-policy/🌳️roots/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import { GlobV1 } from "../../../../../../📦️packages/🟦️typescript/⚙️runtime/🌐️glob/🟦️.ts";

/** 🔎️ Reads portable options without crossing the task argument boundary. */
export function buildOptionV1(args:readonly string[],name:string,short?:string):string|undefined {
  return buildOptionsV1(args,short?[name,short]:[name]).at(-1);
}

/** 🛑️ Reads the last explicit boolean value without consuming literal callback arguments. */
export function buildBooleanOptionV1(args:readonly string[],name:string|readonly string[]):boolean|undefined {
  const names=typeof name==="string"?[name]:name;let selected:boolean|undefined;
  for(let index=0;index<args.length&&args[index]!=="--";index++){
    const argument=args[index]!;
    if(names.some(name=>argument===`--${name}`)){const next=args[index+1];selected=next!=="false";if(next==="true"||next==="false")index++;}
    else if(names.some(name=>argument.startsWith(`--${name}=`))){const value=argument.slice(argument.indexOf("=")+1);if(value!=="true"&&value!=="false")throw Error(`Build option requires a boolean: ${argument}`);selected=value==="true";}
  }
  return selected;
}

/** 🔭️ A task request that only produces the plan and never executes task arguments. */
export function planOnlyInvocationV1(args:readonly string[]):boolean {
  const boundary=args.indexOf("--"),head=boundary<0?args:args.slice(0,boundary);
  return buildBooleanOptionV1(head,"dry-run")===true||head.some(argument=>argument==="--graph"||argument.startsWith("--graph="));
}

/** 📋️ The Semio backend plans these verbs from the admitted graph without installing task dependencies. */
export function semioTaskPlanOnlyV1(tool:string,args:readonly string[]):boolean {
  return tool==="semio"&&["run","run-many","affected"].includes(args[0]??"")&&planOnlyInvocationV1(args);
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
export function buildChangedFilesCommandsV1(head:readonly string[]):readonly (readonly string[])[] {
  const base=buildOptionV1(head,"base")??"HEAD",revision=buildOptionV1(head,"head"),uncommitted=buildBooleanOptionV1(head,"uncommitted")??false,untracked=buildBooleanOptionV1(head,"untracked")??false,commands:string[][]=[];
  if(!untracked||uncommitted)commands.push(["-c","core.fsmonitor=false","diff","--no-renames","--name-only","-z",uncommitted?"HEAD":base,...(revision&&!uncommitted?[revision]:[])]);
  if(untracked||!uncommitted&&!revision)commands.push(["-c","core.fsmonitor=false","ls-files","--others","--exclude-standard","-z"]);
  return commands;
}

/** 📥️ Reads explicit changes or captures Git's changes through the original build invocation. */
export async function buildAffectedFilesV1(root:string,head:readonly string[],invocation:ScriptInvocation):Promise<readonly string[]> {
  const files=buildOptionsV1(head,["files"]).flatMap(value=>value.split(",").filter(Boolean));
  if(files.length||(buildBooleanOptionV1(head,"all")??false))return files;
  const control=scriptCompilerAdmissionControlV1(invocation,"build:affected-files",30_000);
  const results=await Promise.all(buildChangedFilesCommandsV1(head).map(command=>captureOwnedCommandV1("git",command,root,{control})));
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

/** 🧮️ Resolves portable execution selections and forwards literal task arguments. */
export async function selectBuildTasksV1(root:string,graph:BuildGraphV1,args:readonly string[],invocation:ScriptInvocation,affectedProjects:(files:readonly string[])=>Promise<readonly string[]>|readonly string[]=files=>affectedBuildProjectsV1(graph,files),readAffectedFiles:()=>Promise<readonly string[]>=()=>buildAffectedFilesV1(root,args,invocation),control?:ResourceLeaseControl):Promise<{tasks:string[];args:string[];parallel?:number;workers?:boolean;skipCache:boolean;skipRemoteCache:boolean;excludeDependencies:boolean;bail:boolean;verbose:boolean;outputStyle?:"stream"|"stream-without-prefixes"|"static"}> {
  checkScriptInvocation(invocation);
  const boundary=args.indexOf("--"),head=args.slice(0,boundary<0?undefined:boundary),forwarded=boundary<0?[]:args.slice(boundary+1),operation=head[0];
  const enabled=(names:string[])=>buildBooleanOptionV1(head,names.map(name=>name.slice(2)))??false;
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
  }else if(operation==="exec"){
    if(!forwarded.length)throw Error("Expected repo exec --projects=<projects> -- <command>");
    for(const project of projects){
      graph.projects[project]!.targets["repo-exec"]={execution:{kind:"command",program:forwarded[0]!,args:forwarded.slice(1),cwd:graph.projects[project]!.root,forwardAllArgs:true},cache:false,outputs:[]};
      tasks.push(project+":repo-exec");
    }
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
  const {parallel,workers}=buildDispatchOptionsV1(head);
  return {bail:buildBooleanOptionV1(head,"bail")??false,verbose:buildBooleanOptionV1(head,"verbose")??process.env.SEMIO_BUILD_VERBOSE==="true",outputStyle:(buildOptionV1(head,"output")??buildOptionV1(head,"output-style")) as "stream"|"stream-without-prefixes"|"static"|undefined,tasks,args:operation==="exec"?[]:[...forwarded],...(parallel?{parallel}:{}),...(workers===undefined?{}:{workers}),skipCache:enabled(["--skip-cache"]),skipRemoteCache:enabled(["--skip-remote-cache"]),excludeDependencies:enabled(["--exclude-dependencies","--exclude-task-dependencies"])};
}

/** 🔁️ Watches the checkout and runs the target as an owned public Repo child on each change. */
export function watchBuildTargetV1(root:string,graph:BuildGraphV1,target:string,invocation:ScriptInvocation,phase:ResourceLeaseControl,child:BuildWatchChildPortV1):Promise<void>{
 return watchBuildInvocationV1(root,graph,["watch","--all","--include-global-files","--","repo","run",target,"--output=stream"],invocation,phase,{initial:true,child});
}

/** 👁️ Watches source events beneath the exact active issued phase through descendant drainage. */
export async function watchBuildInvocationV1(root:string,graph:BuildGraphV1,args:readonly string[],invocation:ScriptInvocation,phaseControl:ResourceLeaseControl,options:{initial?:boolean;readonly child:BuildWatchChildPortV1;readonly openWatch?:typeof openWatchSetV1}):Promise<void> {
  requireIssuedResourceControlInvocationV1(phaseControl,invocation);checkResourceLeaseControl(phaseControl);
  const controller=new AbortController(),control=createRequestedIssuedResourceControlV1(phaseControl,0,controller.signal),check=()=>checkResourceLeaseControl(control);
  const boundary=args.indexOf("--"),command=boundary<0?[]:args.slice(boundary+1);
  if(!command.length)throw Error("Expected repo watch --projects=<projects> -- <command>");
  const includeGlobal=buildBooleanOptionV1(args.slice(0,boundary),"include-global-files")===true;
  const {watchBuildChildArgumentsV1,buildWatchChangesEnvironmentV1,watchBuildChangeLimitsV1}=await import("./👁️watch/🟦️.ts");check();const child=watchBuildChildArgumentsV1(root,command);
  if(child){options.child.readOwnedBuildInvocationV1(root,invocation,child);check();}
  const names=selectBuildProjectsV1(graph,buildOptionsV1(args,["projects","p"]).flatMap(value=>value.split(",").filter(Boolean)),buildOptionsV1(args,["exclude"]).flatMap(value=>value.split(",").filter(Boolean))),changed=new Set<string>();
  let pending:ReturnType<typeof setTimeout>|undefined,deadline:ReturnType<typeof setTimeout>|undefined,running=Promise.resolve(),busy=false,stopped=false,failure:{error:unknown}|undefined,finish:(()=>void)|undefined;
  const stop=()=>{stopped=true;finish?.();},error=(error:unknown)=>{failure??={error};controller.abort(error);stop();},armDeadline=()=>{const remaining=check();if(remaining!==null)deadline=setTimeout(()=>{try{armDeadline();}catch(fault){error(fault);}},Math.max(1,Math.ceil(remaining)));},progress=async()=>{check();await advanceScriptInvocation(invocation,"build:watch","running");check();};
  const flush=()=>{if(stopped||busy||!changed.size)return;const files=[...changed];changed.clear();busy=true;running=Promise.resolve().then(async()=>{if(stopped)return;check();const changes={files,projects:names};
   if(child){await options.child.runOwnedBuildChildInvocationV1(root,child,invocation,control,changes);check();}
   else{await progress();const milliseconds=compilerAdmissionBudgetV1(control);await runOwnedCommand(command[0]!,command.slice(1),root,"build:watch",scriptInvocationBudget(invocation,milliseconds),{signal:control.signal,env:scriptInvocationEnvironment(invocation,{...process.env,...buildWatchChangesEnvironmentV1(changes)}),onProgress:progress});check();}
  }).catch(error=>{failure??={error};controller.abort(failure.error);stop();}).finally(()=>{busy=false;if(!stopped&&changed.size)pending=setTimeout(flush,200);});};
  check();const watcher=(options.openWatch??openWatchSetV1)({root,layout:watchLayoutV1("nx"),onError:error,listener:(_event,filename)=>{
    if(stopped||!filename)return;try{check();}catch(fault){error(fault);return;}const path=filename.toString().replaceAll("\\","/");
    if(isOpaqueSourcePathV1(path)||path.split("/").some(part=>[...cachePolicy.generatedDirectories,".git",".🧬semio","temp"].includes(part)))return;
    if(path.split("/").some((part,index,parts)=>ownership.collections.names.includes(part)&&parts[index-1]!==ownership.collections.moduleMember))return;
    const selected=names.some(name=>graph.projects[name]!.root==="."||path.startsWith(graph.projects[name]!.root+"/")),global=includeGlobal&&!Object.values(graph.projects).some(project=>project.root!=="."&&path.startsWith(project.root+"/"));
    if(!selected&&!global)return;
    if(path.length>watchBuildChangeLimitsV1.path||!changed.has(path)&&changed.size>=watchBuildChangeLimitsV1.files){error(Error("Bounded watch source event set required"));return;}
    changed.add(path);if(pending)clearTimeout(pending);pending=setTimeout(flush,200);
  }});
  try{
   await new Promise<void>(done=>{finish=done;control.signal.addEventListener("abort",stop,{once:true});if(control.signal.aborted)stop();else{armDeadline();if(options.initial){changed.add(".");flush();}}});
  }finally{stopped=true;control.signal.removeEventListener("abort",stop);try{watcher.close();}catch(fault){failure??={error:fault};controller.abort(fault);}if(pending)clearTimeout(pending);if(deadline)clearTimeout(deadline);await running;}
  if(failure)throw failure.error;if(!control.signal.aborted)check();
}

/** 🚦️ Refuses unsupported backend flags before publishing or executing any task. */
export function validateBuildTaskArgumentsV1(args:readonly string[]):void {
  if(args[0]==="watch"){const boundary=args.indexOf("--");if(boundary<0||!args[boundary+1]?.length)throw Error("Expected repo watch --projects=<projects> -- <command>");}
  const values=new Set(["projects","p","targets","target","t","exclude","parallel","configuration","c","output","output-style","base","head","files"]),booleans=new Set(["all","skip-cache","skip-remote-cache","exclude-dependencies","exclude-task-dependencies","dry-run","help","verbose","bail","uncommitted","untracked","include-global-files"]),optional=new Set(["graph"]);
  for(let index=args[0]==="run"?2:1;index<args.length&&args[index]!=="--";index++){
    const argument=args[index]!;
    if(!argument.startsWith("-"))throw Error(`Unexpected build argument before --: ${argument}`);
    const equal=argument.indexOf("="),name=(equal<0?argument:argument.slice(0,equal)).replace(/^--?/u,""),value=equal<0?undefined:argument.slice(equal+1);
    if(values.has(name)){if(value===undefined&&(!args[index+1]||args[index+1]!.startsWith("-")))throw Error(`Build option requires a value: ${argument}`);if(value===undefined)index++;}
    else if(booleans.has(name)){if(value!==undefined&&!["true","false"].includes(value))throw Error(`Build option requires a boolean: ${argument}`);if(name==="bail"&&value===undefined&&["true","false"].includes(args[index+1]??""))index++;}
    else if(optional.has(name)){if(value===undefined&&args[index+1]&&!args[index+1]!.startsWith("-"))index++;}
    else throw Error(`Unsupported build option: ${argument}`);
  }
  const output=buildOptionV1(args,"output")??buildOptionV1(args,"output-style");
  for(const name of ["projects","p","targets","target","t","exclude"])for(const pattern of buildOptionsV1(args,[name]).flatMap(value=>value.split(",").filter(Boolean)))buildPatternV1(pattern,"");
  if(output&&!["stream","stream-without-prefixes","static"].includes(output))throw Error(`Unsupported build output style: ${output}`);
  if(args[0]==="affected"&&buildOptionsV1(args,["projects","p"]).length)throw Error("Affected cannot be narrowed with --projects; select the projects with run-many or drop --projects");
}

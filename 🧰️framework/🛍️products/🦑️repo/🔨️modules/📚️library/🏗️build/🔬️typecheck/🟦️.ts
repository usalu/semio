import {spawn} from "node:child_process";
import {listIndexedFileStepsV1,type ListingControlV1} from "./📇️listing/🟦️.ts";
import {drainV1,drainYieldingV1} from "../⏯️steps/🟦️.ts";
import type {withHostCapacityV1} from "../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🟦️.ts";
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readdirSync,readFileSync,realpathSync,renameSync,statSync,writeFileSync} from "node:fs";
import {homedir} from "node:os";
import {typecheckHeapMegabytesV1} from "./🧠️heap/🟦️.ts";
export {typecheckHeapMegabytesV1} from "./🧠️heap/🟦️.ts";
import {basename,dirname,isAbsolute,join,relative,resolve,sep} from "node:path";
import policy from "./🔣️.json" with {type:"json"};
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import nativeCompiler from "./⚙️compiler/🔣️.json" with {type:"json"};
import {validateJsonSchemaSubset} from "../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {parseTypecheckConfigurationV1,publishTypecheckConfigurationV1,typecheckAttemptPathV1,typecheckSelectionPathsV1,typecheckSelectionV1,withTypecheckBuildInfoV1} from "./🔏️configuration/🟦️.ts";
import {declarationDriftV1,type DeclarationDriftV1} from "./🧾️declarations/🟦️.ts";
import {readAskedOwnersV1,typecheckProgramOutputsV1,typecheckStaleTargetsV1,writeAskedOwnersV1,readGeneratorContractsV1,typecheckImportedOwnersV1,typecheckOutputStampV1,readWasmProducersV1,typecheckResolveDeclarationsV1,typecheckMissingModulesV1,typecheckPendingTargetsV1,typecheckProducersV1,type GeneratedInputIndexV1} from "./🏭️generated-inputs/🟦️.ts";
import {refuseTypecheckV1,typecheckTextV1,type TypecheckLanguageV1} from "./📖️texts/🟦️.ts";
import {USED_RECORD_ENVIRONMENT_V1,recordUsedAbsoluteV1,recordUsedV1} from "../../../../../../🔨️modules/🏃️process/🏗️build/📋️used-record/🟦️.ts";
import { refuseBuildV1 } from "../📖️texts/🟦️.ts";

/** 📐️ The closed policy of `repo typecheck`: the projects it checks in, where it looks for importers, the compiler and its cache.
 * @see ./🧬️schema/🔣️.json */
export type TypecheckPolicyV1=Readonly<typeof policy>;
/** 📝️ The closed arguments of `repo typecheck`. */
export type TypecheckOptionsV1=Readonly<{paths:readonly string[];json:boolean;dryRun:boolean;noImporters:boolean;allErrors:boolean;declarations:boolean;local:boolean;language:TypecheckLanguageV1|undefined}>;
/** 📝️ The arguments a run reads: the options of the command without `--local`, which decides where the run happens and not how. */
export type TypecheckRunOptionsV1=Omit<TypecheckOptionsV1,"local">;
/** 🎯️ What the paths name: the files to check, the scripts and declarations to compare, one list per kind. */
export type TypecheckTouchedV1=Readonly<{check:readonly string[];pairs:readonly Readonly<{script:string;declaration:string}>[]}>;
/** 📋️ What a dry run prints: the touched files, their importers and the project each file is checked in. */
export type TypecheckPlanV1=Readonly<{version:1;touched:readonly string[];importers:readonly string[];truncated:boolean;project:string;files:readonly string[]}>;
/** 🩻️ One compiler diagnostic; `checked` is false when it lies in a file the call did not name or import-link. */
export type TypecheckDiagnosticV1=Readonly<{file:string;line:number;column:number;code:string;message:string;checked:boolean}>;
/** 📤️ The structured result of one run. */
export type TypecheckResultV1=Readonly<{version:1;status:"passed"|"failed";seconds:number;files:number;importers:number;truncated:boolean;errors:number;elsewhere:number;drift:readonly (DeclarationDriftV1&Readonly<{declaration:string;script:string}>)[];diagnostics:readonly TypecheckDiagnosticV1[];unrefreshed?:readonly string[];ran?:TypecheckRanV1;unjudged?:readonly string[]}>;
/** 📍️ Where a run happened: on a fleet worker (its name and the seconds) or here with the reason. */
export type TypecheckRanV1=Readonly<{where:"fleet"|"local";worker?:string;seconds?:number;reason:string;detail:string}>;
/** 🔌️ What the compiler step needs and gives back; tests replace it. */
export type TypecheckCompileV1=(request:Readonly<{root:string;script:string;configuration:string;timeoutMs:number;heapMegabytes:number;listOnly?:boolean;includeProgram?:boolean;signal?:AbortSignal;environment?:NodeJS.ProcessEnv;onSpawn?:(pid:number,kill:()=>void)=>(()=>void)|void;capacity?:typeof withHostCapacityV1}>)=>Promise<Readonly<{status:number|null;output:string;files?:readonly string[]}>>;
/** 🧰️ What the run touches besides the checkout; tests replace them. */
export type TypecheckPortsV1=Readonly<{cacheDirectory?:string;generatorCacheDirectory?:string;compile?:TypecheckCompileV1;ensureCompiler?:(signal?:AbortSignal)=>Promise<void>;produceInputs?:(targets:readonly string[],signal?:AbortSignal,settled?:(target:string)=>void)=>Promise<void>;producerIndex?:GeneratedInputIndexV1;liveRoot?:string;notice?:(line:string)=>void;signal?:AbortSignal;now?:()=>number}>;

const rules=policy as TypecheckPolicyV1,valued=["--language"] as const,plain=["--json","--dry-run","--no-importers","--all-errors","--declarations","--local"] as const;
const posix=(path:string):string=>path.split(sep).join("/");
const endsWithAny=(file:string,extensions:readonly string[]):boolean=>extensions.some(extension=>file.endsWith(extension));

/** 🛡️ Reads the policy under its closed schema. */
export function readTypecheckPolicyV1(value:unknown=policy):TypecheckPolicyV1{
 const errors=validateJsonSchemaSubset({$ref:"#/definitions/Policy"},value,schema as never);
 if(errors.length)throw Error("typecheck-policy-invalid:"+JSON.stringify(errors[0]));
 return value as TypecheckPolicyV1;
}

/** 🚩️ The option names the parser accepts, so the operations catalogue can be checked against it. */
export function typecheckOptionNamesV1():{valued:readonly string[];plain:readonly string[]}{return {valued:valued,plain:plain};}

/** 🏴️ The plain options a call set, in declaration order (never the language). */
export function typecheckSetFlagsV1(options:TypecheckOptionsV1):readonly string[]{
 const set:Readonly<Record<string,boolean>>={"--json":options.json,"--dry-run":options.dryRun,"--no-importers":options.noImporters,"--all-errors":options.allErrors,"--declarations":options.declarations,"--local":options.local};
 return plain.filter(flag=>set[flag]);
}

/** 🧷️ Reads `typecheck [options] [--] <path>...`; unknown and unvalued options are refused in both languages, every argument after `--` is a path. */
export function typecheckArgumentsV1(args:readonly string[],limits:TypecheckPolicyV1=rules):TypecheckOptionsV1{
 const flags=new Set<string>(),paths:string[]=[];
 let language:string|undefined,tail=false;
 for(let index=0;index<args.length;index++){
  const argument=args[index]!;
  if(tail||!argument.startsWith("-")||argument==="-"){paths.push(argument);continue;}
  if(argument==="--"){tail=true;continue;}
  const cut=argument.indexOf("="),name=cut<0?argument:argument.slice(0,cut);
  if((valued as readonly string[]).includes(name)){const value=cut<0?args[++index]:argument.slice(cut+1);if(!value||value.startsWith("--"))throw refuseTypecheckV1("usage","option.value",{option:name});language=value;}
  else if((plain as readonly string[]).includes(name)&&cut<0)flags.add(name);
  else throw refuseTypecheckV1("usage","option.unknown",{option:argument});
 }
 if(language!==undefined&&language!=="en"&&language!=="de")throw refuseTypecheckV1("usage","language.unknown",{value:language});
 if(!paths.length&&!flags.has("--declarations"))throw refuseTypecheckV1("usage","usage");
 if(paths.length>limits.limits.maximumFiles)throw refuseTypecheckV1("usage","files.too-many",{maximum:limits.limits.maximumFiles,count:paths.length});
 return Object.freeze({paths:Object.freeze([...new Set(paths)]),json:flags.has("--json"),dryRun:flags.has("--dry-run"),noImporters:flags.has("--no-importers"),allErrors:flags.has("--all-errors"),declarations:flags.has("--declarations"),local:flags.has("--local"),language:language as TypecheckLanguageV1|undefined});
}

const isDeclaration=(file:string,limits:TypecheckPolicyV1):boolean=>endsWithAny(file,limits.declarationExtensions);
const isChecked=(file:string,limits:TypecheckPolicyV1):boolean=>endsWithAny(file,limits.checkExtensions);
const isScript=(file:string,limits:TypecheckPolicyV1):boolean=>endsWithAny(file,limits.scriptExtensions);
const scriptOf=(declaration:string,limits:TypecheckPolicyV1):string=>declaration.slice(0,declaration.length-limits.declarationExtensions.find(extension=>declaration.endsWith(extension))!.length)+limits.scriptExtensions[0]!;
const declarationOf=(script:string,limits:TypecheckPolicyV1):string=>script.slice(0,script.length-limits.scriptExtensions.find(extension=>script.endsWith(extension))!.length)+limits.declarationExtensions[0]!;

const walk=(directory:string,limits:TypecheckPolicyV1,found:string[]):void=>{
 for(const entry of readdirSync(directory,{withFileTypes:true})){
  if(limits.skipDirectories.includes(entry.name))continue;
  const path=join(directory,entry.name);
  if(entry.isDirectory())walk(path,limits,found);
  else if(entry.isFile()&&(isChecked(path,limits)||isScript(path,limits)||isDeclaration(path,limits)))found.push(path);
 }
};

/** 🪞️ An absolute path inside the live checkout, named while the command runs on a frozen source snapshot of it, stands for the same file of the snapshot; any other absolute path stays as it is (and is refused when it lies outside the checkout).
 * @see ../📸️snapshot/🟦️.ts */
export function mapLiveTypecheckPathV1(path:string,snapshotRoot:string,liveRoot:string|undefined):string{
 if(liveRoot===undefined)return path;
 const inside=relative(liveRoot,path);
 return inside===""||inside===".."||inside.startsWith(".."+sep)||isAbsolute(inside)?path:resolve(snapshotRoot,inside);
}

/** 📍️ Resolves each path to checkout-relative POSIX sources: a file as is, a folder as every source file below it; a script stands for its declaration, a declaration for its script, and each pair is kept for the drift law. */
export function resolveTypecheckPathsV1(root:string,directory:string,paths:readonly string[],limits:TypecheckPolicyV1=rules,liveRoot?:string):TypecheckTouchedV1{
 const base=realpathSync(root),live=liveRoot===undefined||!existsSync(liveRoot)?undefined:realpathSync(liveRoot),check=new Set<string>(),pairs=new Map<string,{script:string;declaration:string}>(),relativeOf=(path:string)=>posix(relative(base,path));
 for(const argument of paths){
  const candidate=isAbsolute(argument)?mapLiveTypecheckPathV1(mapLiveTypecheckPathV1(argument,base,liveRoot),base,live):existsSync(resolve(directory,argument))?resolve(directory,argument):resolve(root,argument);
  if(!existsSync(candidate))throw refuseTypecheckV1("missing","path.missing",{path:argument});
  const real=realpathSync(candidate),inside=relative(base,real);
  if(inside===".."||inside.startsWith(".."+sep)||isAbsolute(inside))throw refuseTypecheckV1("invalid","path.outside",{path:argument});
  const files:string[]=[];
  if(statSync(real).isDirectory())walk(real,limits,files);else if(isChecked(real,limits)||isScript(real,limits)||isDeclaration(real,limits))files.push(real);
  if(!files.length)throw refuseTypecheckV1("invalid","path.nothing",{path:argument});
  for(const file of files){
   const name=relativeOf(file);
   if(isDeclaration(file,limits)){const script=scriptOf(name,limits);check.add(name);if(existsSync(resolve(base,script)))pairs.set(name,{script,declaration:name});}
   else if(isScript(file,limits)){const declaration=declarationOf(name,limits);if(existsSync(resolve(base,declaration))){check.add(declaration);pairs.set(declaration,{script:name,declaration});}}
   else check.add(name);
  }
 }
 return Object.freeze({check:Object.freeze([...check].sort()),pairs:Object.freeze([...pairs.values()].sort((left,right)=>left.declaration<right.declaration?-1:1))});
}

const keyOf=(file:string):string=>file.replace(/(?:\.d\.mts|\.mts|\.mjs|\.tsx|\.ts|\.js|\.jsx|\.cjs|\.cts)$/u,"");
const importPattern=/(?:\bfrom|\bimport|\bimport\s*\(|\brequire\s*\()\s*\(?\s*["'`](\.{1,2}\/[^"'`\n]*)["'`]/gu;

/** 🔗️ The relative import specifiers of a source resolved to extensionless checkout-relative keys, so `./x.mjs`, `./x.d.mts` and `./x.ts` meet. */
export function importKeysV1(file:string,text:string):readonly string[]{
 const keys=new Set<string>();
 for(const match of text.matchAll(importPattern))keys.add(keyOf(posix(join(dirname(file),match[1]!))));
 return Object.freeze([...keys]);
}

type IndexV1=Record<string,[number,number,string[]]>;

/** 🗂️ The machine cache directory of one checkout: the variable of the policy, else the user cache of the platform, one folder per checkout. */
export function typecheckCacheDirectoryV1(root:string,environment:NodeJS.ProcessEnv=process.env,limits:TypecheckPolicyV1=rules,platform:string=process.platform,home:string=homedir()):string{
 const chosen=environment[limits.cache.variable];
 if(chosen)return resolve(chosen,createHash("sha256").update(root).digest("hex").slice(0,12));
 const parent=platform==="darwin"?join(home,"Library","Caches"):platform==="win32"?environment.LOCALAPPDATA??join(home,"AppData","Local"):environment.XDG_CACHE_HOME??join(home,".cache");
 return join(parent,"semio",limits.cache.directory,createHash("sha256").update(root).digest("hex").slice(0,12));
}

const writeAtomic=(path:string,text:string):void=>{
 mkdirSync(dirname(path),{recursive:true});
 const temporary=path+"."+process.pid+".tmp";
 writeFileSync(temporary,text);
 renameSync(temporary,path);
};

/** 📇️ The files below the scan roots, from the stored listing of the machine cache when `cacheDirectory` is given: only directories whose stamp changed are read again.
 * @see ./📇️listing/🟦️.ts */
function* scanFileSteps(root:string,limits:TypecheckPolicyV1,cacheDirectory?:string,control?:ListingControlV1):Generator<void,string[]>{
 const roots=limits.scanRoots.map(scan=>resolve(root,scan)).filter(directory=>existsSync(directory));
 if(cacheDirectory!==undefined)try{mkdirSync(cacheDirectory,{recursive:true});}catch{}
 return yield* listIndexedFileStepsV1(roots,{skipDirectories:limits.skipDirectories,accepts:path=>isChecked(path,limits)||isScript(path,limits)||isDeclaration(path,limits),signature:JSON.stringify([limits.checkExtensions,limits.scriptExtensions,limits.declarationExtensions])},cacheDirectory===undefined?undefined:join(cacheDirectory,"listing.json"),{},control);
}
const scanFiles=(root:string,limits:TypecheckPolicyV1,cacheDirectory?:string,control?:ListingControlV1):string[]=>drainV1(scanFileSteps(root,limits,cacheDirectory,control));

/** 🧭️ Finds the files that import any of the targets (`typecheckImporterLevelsV1`, the first level). */
export function typecheckImportersV1(root:string,targets:readonly string[],cacheDirectory:string,limits:TypecheckPolicyV1=rules):readonly string[]{
 return typecheckImporterLevelsV1(root,targets,cacheDirectory,limits)[0]??Object.freeze([]);
}

/** 🧭️ The importers of the targets by distance: the direct ones first, then those that import them, and so on, each level sorted and each file once; reads only the sources whose size or time changed since the last call (the index lives in the machine cache and survives restarts). */
export function typecheckImporterLevelsV1(root:string,targets:readonly string[],cacheDirectory:string,limits:TypecheckPolicyV1=rules):readonly (readonly string[])[]{
 return drainV1(typecheckImporterLevelStepsV1(root,targets,cacheDirectory,limits));
}

/** 🚶️ {@link typecheckImporterLevelsV1} as steps, one per directory and source file. */
export function* typecheckImporterLevelStepsV1(root:string,targets:readonly string[],cacheDirectory:string,limits:TypecheckPolicyV1=rules):Generator<void,readonly (readonly string[])[]>{
 const indexPath=join(cacheDirectory,"imports.json");
 let index:IndexV1={};
 try{index=JSON.parse(readFileSync(indexPath,"utf8")) as IndexV1;}catch{index={};}
 const next:IndexV1={};
 let changed=false;
 for(const path of yield* scanFileSteps(root,limits,cacheDirectory)){
  yield;
  if(!isChecked(path,limits)&&!isDeclaration(path,limits))continue;
  const name=posix(relative(root,path)),stat=statSync(path),known=index[name];
  let row=known;
  if(known===undefined||known[0]!==stat.mtimeMs||known[1]!==stat.size){row=[stat.mtimeMs,stat.size,[...importKeysV1(name,readFileSync(path,"utf8"))]];changed=true;}
  next[name]=row!;
 }
 if(changed||Object.keys(index).length!==Object.keys(next).length)try{writeAtomic(indexPath,JSON.stringify(next));}catch{}
 const levels:(readonly string[])[]=[],seen=new Set(targets.map(keyOf));
 let wanted=new Set(seen);
 while(wanted.size){
  const found=Object.entries(next).filter(([name,row])=>!seen.has(keyOf(name))&&row![2].some(key=>wanted.has(key))).map(([name])=>name).sort();
  if(!found.length)break;
  levels.push(Object.freeze(found));
  wanted=new Set(found.map(keyOf));
  for(const key of wanted)seen.add(key);
 }
 return Object.freeze(levels);
}

/** 🗺️ The project a file is checked in: the first one whose root is the file or holds it, else the fallback; the Next.js modules have their own project so that the ambient globals of `next` never reach a program of the build library.
 * @see ./🧬️schema/🔣️.json */
export function typecheckProjectOfV1(file:string,limits:TypecheckPolicyV1=rules):Readonly<{id:string;tsconfig:string}>{
 return limits.projects.find(project=>project.roots.some(root=>file===root||file.startsWith(root+"/")))??limits.fallback;
}

/** 🧱️ The configuration one compiler call reads: the project's own, with exactly these files, an incremental build file in the machine cache and the type roots of the checkout; nothing in the checkout is written. */
export function typecheckConfigurationV1(root:string,project:Readonly<{id:string;tsconfig:string}>,files:readonly string[],cacheDirectory:string,limits:TypecheckPolicyV1=rules,paths:Readonly<Record<string,readonly string[]>>={}):string{
 const selection=typecheckSelectionV1(project,files,limits.compiler.typeRoots,paths),{incremental}=typecheckSelectionPathsV1(cacheDirectory,project.id,selection);
 return JSON.stringify({extends:resolve(root,project.tsconfig),compilerOptions:{noEmit:true,incremental:true,tsBuildInfoFile:incremental,typeRoots:[resolve(root,limits.compiler.typeRoots)],pretty:false,...Object.keys(paths).length?{paths}:{}},include:[],files:files.map(file=>resolve(root,file))},null,1);
}

const diagnosticPattern=/^(.+?)\((\d+),(\d+)\): error (TS\d+): (.*)$/u,bareDiagnosticPattern=/^error (TS\d+): (.*)$/u;

/** 🩺️ Reads the plain compiler output into diagnostics; indented lines continue the message of the one before. */
export function typecheckDiagnosticsV1(output:string,root:string,checked:ReadonlySet<string>,limits:TypecheckPolicyV1=rules):readonly TypecheckDiagnosticV1[]{
 const rows:TypecheckDiagnosticV1[]=[],cut=(text:string)=>text.slice(0,limits.limits.errorCharacters);
 for(const line of output.split(/\r?\n/u)){
  const match=diagnosticPattern.exec(line),bare=match?null:bareDiagnosticPattern.exec(line);
  if(match){const file=posix(isAbsolute(match[1]!)?relative(root,match[1]!):match[1]!);rows.push({file,line:Number(match[2]),column:Number(match[3]),code:match[4]!,message:cut(match[5]!),checked:checked.has(file)});}
  else if(bare)rows.push({file:"",line:0,column:0,code:bare[1]!,message:cut(bare[2]!),checked:true});
  else if(/^\s+\S/u.test(line)&&rows.length){const last=rows[rows.length-1]!;rows[rows.length-1]={...last,message:cut(last.message+" "+line.trim())};}
 }
 return Object.freeze(rows);
}


/** 📜️ Takes the compiler's own file list out of its output (lines that are absolute paths of existing files, printed by `--listFiles`): the files are recorded as used by a frozen command and the rest of the output is returned. */
export function typecheckSplitFileListV1(output:string,root:string,environment:NodeJS.ProcessEnv=process.env):string{
 return typecheckCompilerFilesV1(output,root,environment).output;
}

/** 📝️ Separates compiler diagnostics from the physical program files emitted by the same invocation. */
export function typecheckCompilerFilesV1(output:string,root:string,environment:NodeJS.ProcessEnv=process.env):Readonly<{files:string[];output:string}>{
 const listed:string[]=[],kept=output.split(/\r?\n/u).filter(line=>{
  if(!isAbsolute(line))return true;
  try{if(!statSync(line).isFile())return true;}catch{return true;}
  listed.push(line);
  return false;
 });
 recordUsedAbsoluteV1(environment,root,listed);
 return {files:listed,output:kept.join("\n")};
}

/** ⚙️ Runs the compiler script under the runtime that runs this program, without a shell; stopped at the budget or when the signal fires. Inside a frozen command it also asks the compiler for its file list and records it as the files the check used. */
export const typecheckCompileV1:TypecheckCompileV1=async request=>{
 const {withTypecheckCompilerCapacityV1,typecheckSelectionFilesV1}=await import("./🛂️capacity/🟦️.ts");
 return withTypecheckCompilerCapacityV1(request.environment??process.env,request.signal,async (environment,signal)=>{
 request={...request,environment,signal};
 if(process.env[nativeCompiler.definitions.Port.const.environment]){
  const {nativeTypecheckCompileV1}=await import("./⚙️compiler/🟦️.ts");
  const result=await nativeTypecheckCompileV1(request);
  if(result!==undefined)return result;
 }
 const cache=dirname(request.configuration),selection=parseTypecheckConfigurationV1(basename(request.configuration));
 const execute=(attempt?:string):ReturnType<TypecheckCompileV1>=>new Promise((finish,fail)=>{
 const child=spawn(process.execPath,[request.script,"-p",request.configuration,...attempt===undefined?[]:["--tsBuildInfoFile",typecheckAttemptPathV1(cache,attempt)],...request.listOnly===true?["--listFilesOnly"]:request.includeProgram||process.env[USED_RECORD_ENVIRONMENT_V1]!==undefined?["--listFiles"]:[]],{cwd:request.root,stdio:["ignore","pipe","pipe"],signal:request.signal,env:{...environment,NO_COLOR:"1",NODE_OPTIONS:/--max-old-space-size/u.test(environment.NODE_OPTIONS??"")?environment.NODE_OPTIONS:((environment.NODE_OPTIONS??"")+" --max-old-space-size="+request.heapMegabytes).trim()}});
 let output="",stopped=false,failure:Error|undefined,release:(()=>void)|void;
 try{if(request.onSpawn&&child.pid!==undefined)release=request.onSpawn(child.pid,()=>child.kill());}catch(error){failure=error instanceof Error?error:new Error(String(error));child.kill();}
 const timer=setTimeout(()=>{stopped=true;child.kill();},request.timeoutMs);
 child.stdout.on("data",chunk=>{output+=chunk;});
 child.stderr.on("data",chunk=>{output+=chunk;});
 child.on("error",error=>{clearTimeout(timer);if(child.pid===undefined)fail(error);else failure=error;});
 child.on("close",(status,signal)=>{
  clearTimeout(timer);release?.();
  if(failure){fail(failure);return;}
  if(!stopped&&status!==null&&request.includeProgram){finish({status,...typecheckCompilerFilesV1(output,request.root)});return;}
  const diagnostics=stopped?output+"\n[timeout]":request.listOnly===true?output:typecheckSplitFileListV1(output,request.root);
  if(status===null&&!stopped){fail(new Error([signal??"UNKNOWN",diagnostics.trim()].filter(Boolean).join("\n")));return;}
  finish({status:stopped?null:status,output:diagnostics});
 });
 });
 return selection?withTypecheckBuildInfoV1(request.configuration,typecheckSelectionPathsV1(cache,selection.project,selection.selection).incremental,
  request.listOnly===true,request.signal,execute):execute();
 },request.capacity,typecheckSelectionFilesV1(request.configuration));
};

/** 🔍️ Every declaration pair below the scan roots, for the whole-tree drift law. */
export function typecheckAllPairsV1(root:string,limits:TypecheckPolicyV1=rules,cacheDirectory?:string,control?:ListingControlV1):TypecheckTouchedV1["pairs"]{
 const pairs:{script:string;declaration:string}[]=[];
 for(const path of scanFiles(root,limits,cacheDirectory,control)){
  if(!isDeclaration(path,limits))continue;
  const declaration=posix(relative(root,path)),script=scriptOf(declaration,limits);
  if(existsSync(resolve(root,script)))pairs.push({script,declaration});
 }
 return Object.freeze(pairs.sort((left,right)=>left.declaration<right.declaration?-1:1));
}

/** 📏️ Compares each pair of a list with the drift law. */
export function typecheckDriftV1(root:string,pairs:TypecheckTouchedV1["pairs"]):TypecheckResultV1["drift"]{
 const rows:(DeclarationDriftV1&{declaration:string;script:string})[]=[];
 for(const pair of pairs)for(const row of declarationDriftV1(readFileSync(resolve(root,pair.script),"utf8"),readFileSync(resolve(root,pair.declaration),"utf8")))rows.push({...row,declaration:pair.declaration,script:pair.script});
 return Object.freeze(rows);
}

/** 🛂️ Validates a plan or a result against its closed schema; the problems are returned, never thrown. */
export function validateTypecheckDocumentV1(definition:"Plan"|"Result"|"Policy",value:unknown):readonly string[]{
 return validateJsonSchemaSubset({$ref:`#/definitions/${definition}`},value,schema as never).map(error=>String(typeof error==="string"?error:(error as {message?:string}).message??JSON.stringify(error)));
}

/** 🩹️ Self-heals a missing compiler: when the script is absent and the run carries an `ensureCompiler` port, announces it in the language of the run and lets `repo dependencies ensure` (progress and cancellation included) restore it; a failed ensure is a typed `failed` refusal, a script still absent a typed `missing` one, a cancellation `cancelled`. */
async function requireCompilerV1(script:string,ports:TypecheckPortsV1,language:TypecheckLanguageV1,limits:TypecheckPolicyV1,notice:(line:string)=>void):Promise<void>{
 if(existsSync(script))return;
 if(ports.ensureCompiler!==undefined){
  notice(typecheckTextV1(language,"compiler.ensuring",{script:limits.compiler.script}));
  try{await ports.ensureCompiler(ports.signal);}catch(error){if(ports.signal?.aborted)throw refuseTypecheckV1("cancelled","cancelled");throw refuseTypecheckV1("failed","compiler.ensure-failed",{reason:String(error instanceof Error?error.message:error).slice(0,limits.limits.errorCharacters)});}
 }
 if(!existsSync(script))throw refuseTypecheckV1("missing","compiler.missing",{script:limits.compiler.script});
}

/** ⏲️ A signal that ends with the signal of the caller or after `milliseconds`, whichever comes first; `expired` tells the bound from the caller, `release` frees the timer and the listener. */
export function boundedSignalV1(signal:AbortSignal|undefined,milliseconds:number):Readonly<{signal:AbortSignal;expired:()=>boolean;release:()=>void}>{
 const controller=new AbortController();let expired=false;
 const stop=()=>controller.abort(signal?.reason),timer=setTimeout(()=>{expired=true;controller.abort();},milliseconds);
 if(signal?.aborted)stop();else signal?.addEventListener("abort",stop,{once:true});
 return Object.freeze({signal:controller.signal,expired:()=>expired,release:()=>{clearTimeout(timer);signal?.removeEventListener("abort",stop);}});
}

/** 🚦️ Judges a finished check: passed when no error is counted and no declaration drifted. A generated output that could not be refreshed (no answer within the bound, its generator failed or is being edited) never fails a check and never waits: the last output that exists is used as it is, and the check lists it as stale (`unrefreshed`; the errors counted against it still fail). Vectors: `🏃️local/🧪️tests/refresh-outcomes.json`, shared with the Rust twin. */
export function typecheckStatusV1(errors:number,drift:number,unrefreshed:readonly string[]):"passed"|"failed"{void unrefreshed;return errors===0&&drift===0?"passed":"failed";}
/** 💬️ Why a production ended: no answer within the bound, or the message of what failed. */
export function productionReasonV1(bound:Readonly<{expired:()=>boolean}>,error:unknown,language:TypecheckLanguageV1,limits:TypecheckPolicyV1):string{
 return bound.expired()?typecheckTextV1(language,"reason.bound",{seconds:Math.round(limits.staleRefreshMs/1000)}):String(error instanceof Error?error.message:error).slice(0,limits.limits.errorCharacters);
}

/** 🗒️ Names the files a call checks: the touched ones and, unless refused or too many, their direct importers, grouped by the project each is checked in. */
export function planTypecheckV1(root:string,touched:TypecheckTouchedV1,options:Pick<TypecheckOptionsV1,"noImporters">,cacheDirectory:string,limits:TypecheckPolicyV1=rules):TypecheckPlanV1&Readonly<{groups:ReadonlyMap<string,Readonly<{project:{id:string;tsconfig:string};files:readonly string[]}>>;found:number;direct:number;unjudged:readonly string[]}>{
 return drainV1(planTypecheckStepsV1(root,touched,options,cacheDirectory,limits));
}

/** 🚶️ {@link planTypecheckV1} as steps, so that a run can be cancelled while the importers are indexed. */
export function* planTypecheckStepsV1(root:string,touched:TypecheckTouchedV1,options:Pick<TypecheckOptionsV1,"noImporters">,cacheDirectory:string,limits:TypecheckPolicyV1=rules):Generator<void,TypecheckPlanV1&Readonly<{groups:ReadonlyMap<string,Readonly<{project:{id:string;tsconfig:string};files:readonly string[]}>>;found:number;direct:number;unjudged:readonly string[]}>>{
 const levels=options.noImporters||!touched.check.length?[]:(yield* typecheckImporterLevelStepsV1(root,touched.check,cacheDirectory,limits)).map(level=>level.filter(file=>!touched.check.includes(file)));
 const direct=levels[0]??[],further=levels.slice(1).flat(),room=Math.max(0,limits.limits.maximumImporters-direct.length),used=[...direct,...further.slice(0,room)].sort(),unjudged=further.slice(room).sort(),truncated=unjudged.length>0;
 const files=[...new Set([...touched.check,...used])].sort(),groups=new Map<string,{project:{id:string;tsconfig:string};files:string[]}>();
 for(const file of files){const project=typecheckProjectOfV1(file,limits),row:{project:{id:string;tsconfig:string};files:string[]}=groups.get(project.id)??{project,files:[] as string[]};row.files.push(file);groups.set(project.id,row);}
 return Object.freeze({version:1,touched:touched.check,importers:used,truncated,project:[...groups.keys()].join(",")||"none",files:Object.freeze(files),groups,found:direct.length+further.length,direct:direct.length,unjudged:Object.freeze(unjudged)});
}

/** 🏃️ Checks the files and compares the pairs: one incremental compiler call per project, then the drift law; the result fails on a diagnostic in a named file, an importer or any drift. */
export async function runTypecheckV1(root:string,touched:TypecheckTouchedV1,options:TypecheckRunOptionsV1,language:TypecheckLanguageV1,ports:TypecheckPortsV1={},limits:TypecheckPolicyV1=rules):Promise<TypecheckResultV1>{
 const now=ports.now??Date.now,begin=now(),notice=ports.notice??(()=>{}),cacheDirectory=ports.cacheDirectory??typecheckCacheDirectoryV1(realpathSync(root)),compile=ports.compile??typecheckCompileV1,script=resolve(root,limits.compiler.script);
 const signalled=()=>{if(ports.signal?.aborted)throw refuseTypecheckV1("cancelled","cancelled");};
 signalled();
 notice(typecheckTextV1(language,"progress.index",{count:touched.check.length}));
 const plan=await drainYieldingV1(planTypecheckStepsV1(root,touched,options,cacheDirectory,limits),ports.signal);
 if(plan.truncated)notice(typecheckTextV1(language,"progress.truncated",{count:plan.unjudged.length,direct:plan.direct,maximum:limits.limits.maximumImporters}));
 const diagnostics:TypecheckDiagnosticV1[]=[],unrefreshed:string[]=[],checked=new Set(plan.files);
 recordUsedV1(process.env,plan.files);
 if(plan.files.length)await requireCompilerV1(script,ports,language,limits,notice);
 for(const {project,files} of plan.groups.values()){
  signalled();
  notice(typecheckTextV1(language,"progress.run",{files:files.length,touched:files.filter(file=>touched.check.includes(file)).length,importers:files.filter(file=>!touched.check.includes(file)).length,project:project.id}));
  const prepare=(paths:Readonly<Record<string,readonly string[]>>={})=>{
   const selection=typecheckSelectionV1(project,files,limits.compiler.typeRoots,paths);
   const {configuration}=typecheckSelectionPathsV1(cacheDirectory,project.id,selection);
   publishTypecheckConfigurationV1(configuration,typecheckConfigurationV1(root,project,files,cacheDirectory,limits,paths),writeAtomic);
   return configuration;
  };
  let configuration=prepare();
  const settledTargets:string[]=[];
  if(ports.produceInputs!==undefined){
   const index=ports.producerIndex??{contracts:readGeneratorContractsV1(),wasm:new Map<string,never>()},live=ports.liveRoot??root;
   let listing:Awaited<ReturnType<TypecheckCompileV1>>|undefined;
   try{listing=await compile({root,script,configuration,timeoutMs:limits.budgetMs,heapMegabytes:typecheckHeapMegabytesV1(limits),listOnly:true,signal:ports.signal});}catch(error){if(ports.signal?.aborted)throw refuseTypecheckV1("cancelled","cancelled");}
   const generatorCache=ports.generatorCacheDirectory??cacheDirectory;
   const read=typecheckProgramOutputsV1(root,listing?.output??"",index.contracts),stale=await typecheckStaleTargetsV1(live,{...index,contracts:read},readAskedOwnersV1(generatorCache));
   if(stale.length){
    const targets=stale.map(row=>row.target);
    notice(typecheckTextV1(language,"progress.stale",{count:targets.length,targets:targets.join(", ")}));
    const observed=new Map(stale.map(row=>[row.target,row])),bound=boundedSignalV1(ports.signal,limits.staleRefreshMs);
    try{await ports.produceInputs(targets,bound.signal,target=>{signalled();const row=observed.get(target);if(!row)throw refuseBuildV1("invalid","typecheck.unexpected-generated-owner-settlement",{target:String(target)});writeAskedOwnersV1(generatorCache,[row]);settledTargets.push(target);observed.delete(target);});signalled();if(observed.size)throw refuseBuildV1("invalid","typecheck.generated-owners-did-not-settle",{value:[...observed.keys()].join(", ")});}
    catch(error){
     signalled();
     unrefreshed.push(...observed.keys());
     const reason=productionReasonV1(bound,error,language,limits);
     notice(typecheckTextV1(language,"progress.unrefreshed",{count:unrefreshed.length,targets:unrefreshed.join(", "),reason}));
    }
    finally{bound.release();}
    signalled();
   }
  }
  let outcome:Awaited<ReturnType<TypecheckCompileV1>>;
  try{outcome=await compile({root,script,configuration,timeoutMs:limits.budgetMs,heapMegabytes:typecheckHeapMegabytesV1(limits),signal:ports.signal});}
  catch(error){if(ports.signal?.aborted)throw refuseTypecheckV1("cancelled","cancelled");throw refuseTypecheckV1("failed","compiler.failed",{reason:String(error instanceof Error?error.message:error).slice(0,limits.limits.errorCharacters)});}
  if(outcome.status===null)throw refuseTypecheckV1("timeout","compiler.timeout",{seconds:Math.round(limits.budgetMs/1000)});
  let found=typecheckDiagnosticsV1(outcome.output,root,checked,limits);
  let declarations:Awaited<ReturnType<typeof typecheckResolveDeclarationsV1>>|undefined;
  const producers=ports.produceInputs===undefined?[]:typecheckProducersV1(root,typecheckMissingModulesV1(found),ports.producerIndex??{contracts:readGeneratorContractsV1(),wasm:readWasmProducersV1(root,limits)});
  if(ports.produceInputs!==undefined&&producers.length){
   const targets=typecheckPendingTargetsV1(root,producers,ports.liveRoot);
   if(targets.length){
    notice(typecheckTextV1(language,"progress.generate",{count:targets.length,targets:targets.join(", ")}));
    const bound=boundedSignalV1(ports.signal,limits.staleRefreshMs);
    try{await ports.produceInputs(targets,bound.signal);}catch(error){if(ports.signal?.aborted)throw refuseTypecheckV1("cancelled","cancelled");throw refuseTypecheckV1("failed","generate.failed",{reason:productionReasonV1(bound,error,language,limits)});}finally{bound.release();}
    signalled();
   }
   try{declarations=await typecheckResolveDeclarationsV1(root,producers,ports.liveRoot,undefined,ports.signal);}
   catch(error){signalled();throw refuseTypecheckV1("failed","generate.failed",{reason:String(error instanceof Error?error.message:error).slice(0,limits.limits.errorCharacters)});}
   configuration=prepare(declarations.paths);
   try{outcome=await compile({root,script,configuration,timeoutMs:limits.budgetMs,heapMegabytes:typecheckHeapMegabytesV1(limits),signal:ports.signal});await declarations.recheck();}
   catch(error){if(ports.signal?.aborted)throw refuseTypecheckV1("cancelled","cancelled");throw refuseTypecheckV1("failed","compiler.failed",{reason:String(error instanceof Error?error.message:error).slice(0,limits.limits.errorCharacters)});}
   if(outcome.status===null)throw refuseTypecheckV1("timeout","compiler.timeout",{seconds:Math.round(limits.budgetMs/1000)});
   found=typecheckDiagnosticsV1(outcome.output,root,checked,limits);
  }
  if(ports.produceInputs!==undefined&&found.length){
   const contracts=ports.producerIndex?.contracts??readGeneratorContractsV1(),owners=typecheckImportedOwnersV1(root,found.map(row=>row.file),contracts,[...settledTargets,...producers.map(row=>row.target)]);
   if(owners.length){
    const live=ports.liveRoot??root,before=typecheckOutputStampV1(live,contracts,owners);
    notice(typecheckTextV1(language,"progress.imported",{count:owners.length,targets:owners.join(", ")}));
    const bound=boundedSignalV1(ports.signal,limits.staleRefreshMs);
    try{await ports.produceInputs(owners,bound.signal);}
    catch(error){
     signalled();
     unrefreshed.push(...owners);
     notice(typecheckTextV1(language,"progress.unrefreshed",{count:owners.length,targets:owners.join(", "),reason:productionReasonV1(bound,error,language,limits)}));
    }
    finally{bound.release();}
    signalled();
    if(typecheckOutputStampV1(live,contracts,owners)!==before){
     try{outcome=await compile({root,script,configuration,timeoutMs:limits.budgetMs,heapMegabytes:typecheckHeapMegabytesV1(limits),signal:ports.signal});await declarations?.recheck();}
     catch(error){if(ports.signal?.aborted)throw refuseTypecheckV1("cancelled","cancelled");throw refuseTypecheckV1("failed","compiler.failed",{reason:String(error instanceof Error?error.message:error).slice(0,limits.limits.errorCharacters)});}
     if(outcome.status===null)throw refuseTypecheckV1("timeout","compiler.timeout",{seconds:Math.round(limits.budgetMs/1000)});
     found=typecheckDiagnosticsV1(outcome.output,root,checked,limits);
    }
   }
  }
  diagnostics.push(...found);
  if(outcome.status!==0&&!diagnostics.length)throw refuseTypecheckV1("failed","compiler.failed",{reason:outcome.output.trim().slice(0,limits.limits.errorCharacters)||"exit "+outcome.status});
 }
 signalled();
 const drift=typecheckDriftV1(root,options.declarations?typecheckAllPairsV1(root,limits):touched.pairs),counted=diagnostics.filter(row=>options.allErrors||row.checked),errors=counted.length;
 return Object.freeze({version:1,status:typecheckStatusV1(errors,drift.length,unrefreshed),seconds:Math.round((now()-begin)/10)/100,files:plan.files.length,importers:plan.importers.length,truncated:plan.truncated,errors,elsewhere:diagnostics.length-errors,drift,diagnostics:Object.freeze(counted.slice(0,limits.limits.maximumDiagnostics)),...unrefreshed.length?{unrefreshed:Object.freeze([...unrefreshed])}:{},...plan.unjudged.length?{unjudged:plan.unjudged}:{}});
}

/** 📃️ Renders a plan, one line per file. */
export function renderTypecheckPlanV1(plan:TypecheckPlanV1,language:TypecheckLanguageV1):string{
 return plan.files.map(file=>typecheckTextV1(language,"plan.row",{kind:plan.touched.includes(file)?"touched":"importer",file})).join("\n");
}

/** 🖨️ Renders a result: the diagnostics, the drift, then the totals. */
export function renderTypecheckResultV1(result:TypecheckResultV1,language:TypecheckLanguageV1):string{
 const lines=result.diagnostics.map(row=>typecheckTextV1(language,"row.error",{file:row.file,line:row.line,column:row.column,code:row.code,message:row.message}));
 for(const row of result.drift){
  if(row.kind==="undeclared")lines.push(typecheckTextV1(language,"row.drift.undeclared",{declaration:row.declaration,name:row.name}));
  else if(row.kind==="phantom")lines.push(typecheckTextV1(language,"row.drift.phantom",{declaration:row.declaration,name:row.name,script:row.script}));
  else lines.push(typecheckTextV1(language,"row.drift.arity",{declaration:row.declaration,name:row.name,script:row.script,found:row.found??"",expected:row.expected??""}));
 }
 if(result.unjudged?.length)lines.push(typecheckTextV1(language,"row.unjudged",{count:result.unjudged.length,files:result.unjudged.slice(0,20).join(", ")}));
 for(const target of result.unrefreshed??[])lines.push(typecheckTextV1(language,"row.unrefreshed",{target}));
 const shared={files:result.files,importers:result.importers,elsewhere:result.elsewhere,seconds:result.seconds};
 lines.push(result.status==="passed"?(result.unrefreshed?.length?typecheckTextV1(language,"totals.passedStale",{...shared,stale:result.unrefreshed.length}):typecheckTextV1(language,"totals.passed",shared)):typecheckTextV1(language,"totals.failed",{...shared,errors:result.errors,drift:result.drift.length}));
 return lines.join("\n");
}

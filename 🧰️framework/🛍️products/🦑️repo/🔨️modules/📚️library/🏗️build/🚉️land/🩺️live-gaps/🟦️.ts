/** 🩺️ Three quick checks of the live tree before a landing builds its overlay: the repo tools, the relative imports of the libraries and the manifests the Cargo workspaces name. A gap the changeset does not close ends the landing at once.
 * @see ../🧭️flow/🟦️.ts @see ../../../../🤝️shared-worktree/🧩️change-group/🧰️tool-check/🏃️run/🟦️.ts `runToolCheckV1` */
import {existsSync,mkdirSync,readdirSync,statSync,writeFileSync} from "node:fs";
import {dirname,join,posix,relative,resolve,sep} from "node:path";
import {bindCatalogV1,textV1,type TextValuesV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import {runtimeParseTomlV1} from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/📄️parse/🟦️.ts";
import {machinePathV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import type {ToolRunV1} from "../../../../🤝️shared-worktree/🧩️change-group/🧰️tool-check/🏃️run/🟦️.ts";
import {rustReadManifestV1} from "../../🦀️rust-change/🧭️ownership/🟦️.ts";
import rust from "../../🦀️rust-change/🔣️.json" with {type:"json"};
import {readTestFilePolicyV1} from "../../🔬️test-file/🟦️.ts";
import {affectedClosureV1,affectedDeclaredTestV1,affectedGraphV1} from "../../🔬️test-file/🎯️affected/🟦️.ts";
import {typecheckCacheDirectoryV1} from "../../🔬️typecheck/🟦️.ts";
import {LAND_TOOLS_ROOT_V1} from "../🔬️gates/🧰️tool-check/🟦️.ts";
import {landResolveSpecifierV1} from "../🧭️resolver/🟦️.ts";
import {landLiveBytesV1,landLiveTextV1} from "../📖️live-read/🟦️.ts";
import {landSpecifiersV1} from "../🔭️scan/🟦️.ts";
import type {LandChangesetV1} from "../🟦️.ts";
import policy from "./🔣️.json" with {type:"json"};
import texts from "./📖️texts/🔣️.json" with {type:"json"};

/** 📏️ What the checks look at. @see ./🧬️schema/🔣️.json */
export type LandLiveGapsPolicyV1=Readonly<typeof policy>;
/** 🕳️ One gap of the live tree: who names it, what is missing, and for an import the specifier as written; `line` replaces the standard sentence. */
export type LandGapV1=Readonly<{kind:"tool"|"import"|"manifest";file:string;target:string;specifier?:string;line?:string}>;
/** 🔌️ One run of the tool check. */
export type LandGapToolPortV1=(run:ToolRunV1)=>Promise<Readonly<{findings:readonly Readonly<{kind:string;path:string;line:number;target:string|null;reason:string}>[]}>>;
type LanguageV1="en"|"de";

const CATALOG=bindCatalogV1("land-live-gaps",texts);
const say=(language:LanguageV1,key:keyof typeof texts.messages,values:TextValuesV1={}):string=>textV1(CATALOG.catalog,key,language,values);
const stem=(path:string):string=>path.replace(/(?:\.d\.[mc]?ts|\.[mc]?[jt]sx?)$/u,"");

/** 📥️ The imports without a target: `blocking` ones sit in a source that came or changed within `changedWithinHours` (by change time, since a replicated file keeps its old modification time) or in one the changeset runs into, `older` ones elsewhere. */
export type LandImportReportV1=Readonly<{blocking:readonly LandGapV1[];older:readonly LandGapV1[];files:number;checked:number}>;

/** 📥️ Looks for relative imports of the live tree that resolve to nothing (one the stage itself introduces is the dangling-imports gate's to judge). Candidates come from the import index of `affectedGraphV1` (only changed sources are read again) and from the recently changed sources; each is confirmed on the live bytes. The changeset runs into what its files, the tests they select and everything those import reach. */
export async function landImportGapsV1(input:Readonly<{root:string;changeset:Pick<LandChangesetV1,"entries"|"bytes">;rules?:LandLiveGapsPolicyV1["imports"];cache?:string;signal?:AbortSignal;now?:number}>):Promise<LandImportReportV1>{
 const {root,changeset,signal}=input,rules=input.rules??policy.imports,since=(input.now??Date.now())-rules.changedWithinHours*3_600_000,skipped=new Set(rules.skipped);
 const source=(file:string):boolean=>rules.extensions.some(extension=>file.endsWith(extension))&&!file.endsWith(".d.ts")&&!file.split("/").some(part=>skipped.has(part));
 const operations=new Map(changeset.entries.map(entry=>[entry.path,entry.op]));
 const textOf=(file:string):string|undefined=>{if(operations.get(file)==="delete")return undefined;const staged=changeset.bytes.get(file);if(staged!==undefined)return Buffer.from(staged).toString("utf8");try{return landLiveTextV1(join(root,file));}catch{return undefined;}};
 const specifiersOf=(file:string):readonly string[]=>{const text=textOf(file);return text===undefined?[]:landSpecifiersV1(text);};
 const liveSpecifiersOf=(file:string):ReadonlySet<string>=>{try{return new Set(landSpecifiersV1(landLiveTextV1(join(root,file))));}catch{return new Set();}};
 let steps=0;const pause=async():Promise<void>=>{if(++steps%200===0){await new Promise(setImmediate);signal?.throwIfAborted();}};
 const recent=new Set<string>(),pending=[...rules.roots];let files=0;
 while(pending.length>0){
  const directory=pending.pop()!;
  let rows;try{rows=readdirSync(join(root,directory),{withFileTypes:true});}catch{continue;}
  for(const row of rows){
   const file=directory+"/"+row.name;
   if(row.isDirectory()){if(!skipped.has(row.name))pending.push(file);continue;}
   if(!row.isFile()||!source(file))continue;
   files++;await pause();
   try{if(statSync(join(root,file)).ctimeMs>=since)recent.add(file);}catch{}
  }
 }
 const testing=readTestFilePolicyV1(),affected=testing.affected,cache=input.cache??typecheckCacheDirectoryV1(resolve(root));
 const graphs=[affected,{...affected,scanRoots:rules.beside.roots,skipDirectories:[...affected.skipDirectories,...rules.beside.skipped],indexFile:rules.beside.indexFile}].map(scan=>{signal?.throwIfAborted();return affectedGraphV1(root,scan,[...testing.extensions],cache,landLiveTextV1);});
 const candidates=new Set<string>();
 for(const graph of graphs)for(const [key,importers] of graph.importers){
  if(graph.files.has(key)||graph.files.has(key+"/index")||["",".ts",".tsx",".mts",".mjs",".js",".json",".d.ts",".d.mts"].some(suffix=>existsSync(join(root,key+suffix))))continue;
  for(const importer of importers)if(source(importer))candidates.add(importer);
 }
 const reached=new Set<string>(),queue=changeset.entries.map(entry=>entry.path);
 for(const entry of changeset.entries)for(const graph of graphs){
  queue.push(...(await affectedClosureV1(graph,entry.path,affected.maximumDepth)).tests);
  const beside=affectedDeclaredTestV1(graph,entry.path,affected);
  if(beside!==undefined)queue.push(beside);
 }
 while(queue.length>0){
  const file=queue.pop()!;
  if(reached.has(file)||!source(file))continue;
  reached.add(file);await pause();
  for(const specifier of specifiersOf(file)){
   const found=landResolveSpecifierV1(dirname(join(root,file)),specifier);
   if(found!==undefined)queue.push(relative(root,found).split(sep).join("/"));
  }
 }
 const blocking:LandGapV1[]=[],older:LandGapV1[]=[],scanned=new Set([...recent,...candidates,...reached]);
 for(const file of scanned){
  await pause();
  const live=liveSpecifiersOf(file);
  for(const specifier of specifiersOf(file))if(live.has(specifier)&&landResolveSpecifierV1(dirname(join(root,file)),specifier)===undefined)(recent.has(file)||reached.has(file)?blocking:older).push({kind:"import",file,specifier,target:posix.join(posix.dirname(file),specifier.split(/[?#]/u,1)[0]!)});
 }
 signal?.throwIfAborted();
 const ordered=(gaps:LandGapV1[]):LandGapV1[]=>gaps.sort((left,right)=>(left.file+left.target<right.file+right.target?-1:1));
 return {blocking:ordered(blocking),older:ordered(older),files,checked:scanned.size};
}

/** 🔗️ The manifests one manifest names: workspace members, path dependencies (also shared and patched ones). A member pattern stays a pattern; an unreadable manifest throws. */
export function landManifestReferencesV1(manifest:string,text:string):readonly string[]{
 const document=runtimeParseTomlV1(text) as Record<string,any>,directory=posix.dirname(manifest),paths:string[]=[...document.workspace?.members??[]];
 for(const tables of [document.workspace?.dependencies,...Object.values(document.patch??{})])for(const row of Object.values((tables??{}) as Record<string,{path?:unknown}>))if(typeof row?.path==="string")paths.push(row.path);
 for(const row of rustReadManifestV1(text).dependencies)if(row.path!==undefined)paths.push(row.path);
 return [...new Set(paths.map(path=>posix.join(directory,path,rust.manifestName??"Cargo.toml")))];
}

/** 📦️ Follows the root workspaces and lists every manifest that is named and not on the tree, with the manifest that names it. `listed` is asked only for a member pattern. */
export async function landManifestGapsV1(root:string,listed:()=>Promise<readonly string[]>,rules:LandLiveGapsPolicyV1["manifests"]=policy.manifests,signal?:AbortSignal):Promise<readonly LandGapV1[]>{
 const gaps:LandGapV1[]=[],seen=new Set<string>(),pending=rules.roots.filter(path=>existsSync(join(root,path)));
 while(pending.length>0){
  signal?.throwIfAborted();
  const manifest=pending.pop()!;
  if(seen.has(manifest))continue;
  seen.add(manifest);
  for(const named of landManifestReferencesV1(manifest,landLiveTextV1(join(root,manifest)))){
   if(named.includes("*")){const pattern=new Bun.Glob(named);pending.push(...(await listed()).filter(path=>pattern.match(path)));}
   else if(existsSync(join(root,named)))pending.push(named);
   else gaps.push({kind:"manifest",file:manifest,target:named});
  }
 }
 return gaps.sort((left,right)=>(left.file+left.target<right.file+right.target?-1:1));
}

/** 🩹️ Whether the changeset closes a gap: it deletes who names it, writes what is missing, or rewrites the namer so that it no longer names it. */
export function landGapClosedV1(gap:LandGapV1,entries:LandChangesetV1["entries"],bytes:LandChangesetV1["bytes"]):boolean{
 if(entries.some(entry=>entry.op==="delete"&&entry.path===gap.file))return true;
 if(gap.kind==="tool")return false;
 const written=entries.filter(entry=>entry.op==="write").map(entry=>entry.path);
 if(written.some(path=>path===gap.target||gap.kind==="import"&&(stem(path)===stem(gap.target)||stem(path)===gap.target+"/index"||path===gap.target+".json")))return true;
 const own=bytes.get(gap.file);
 if(own===undefined)return false;
 const text=Buffer.from(own).toString("utf8");
 try{return gap.kind==="import"?!landSpecifiersV1(text).includes(gap.specifier!):!landManifestReferencesV1(gap.file,text).includes(gap.target);}catch{return false;}
}

/** 🧰️ The findings of the tool check on the live tree that the tree with the changeset on top still has. */
export async function landToolGapsV1(input:Readonly<{root:string;language:LanguageV1;changeset:LandChangesetV1;signal?:AbortSignal}>,port:LandGapToolPortV1):Promise<readonly LandGapV1[]>{
 const {root,language,changeset,signal}=input,run={root,language,live:true,...signal?{signal}:{}},live={read:(path:string):Uint8Array|undefined=>{try{return landLiveBytesV1(join(root,path));}catch{return undefined;}}},found=(await port({...run,view:live})).findings;
 if(found.length===0)return [];
 const operations=new Map(changeset.entries.map(entry=>[entry.path,entry.op])),view={read:(path:string):Uint8Array|undefined=>operations.get(path)==="delete"?undefined:changeset.bytes.get(path)??live.read(path)};
 const left=new Set((await port({...run,view})).findings.map(row=>[row.kind,row.path,row.target??""].join("\0")));
 return found.map(row=>({kind:"tool" as const,file:row.path,target:row.target??"-",line:row.path+":"+row.line+" ("+row.kind+") "+(row.target??"-")+": "+row.reason,...left.has([row.kind,row.path,row.target??""].join("\0"))?{}:{specifier:"closed"}}));
}

/** 🎛️ The checks and their seams; tests replace them. */
export type LandLiveGapsPortsV1=Readonly<{tool?:LandGapToolPortV1;rules?:LandLiveGapsPolicyV1;now?:()=>number}>;

/** 🚦️ Runs the three checks of the live tree beside each other, says for each what it found and how long it took (a check that cannot run says so and never passes), and returns the lines that end the landing: every gap the changeset does not close. A checkout without the repo tools has nothing to check. */
export async function landLiveGapsV1(input:Readonly<{root:string;changeset:LandChangesetV1;environment:NodeJS.ProcessEnv;language:LanguageV1;notice:(line:string)=>void;signal?:AbortSignal;log?:string}>,ports:LandLiveGapsPortsV1={}):Promise<readonly string[]>{
 const {root,changeset,language,notice,signal}=input,rules=ports.rules??policy,now=ports.now??Date.now;
 if(!existsSync(join(root,LAND_TOOLS_ROOT_V1)))return [];
 const listed=async():Promise<readonly string[]>=>{
  const [{rustManifestIndexV1},{connectChangeJournalV1},{RESIDENT_EXCLUDES_V1}]=await Promise.all([import("../../🦀️rust-change/🗂️manifests/🟦️.ts"),import("../../🏡️resident/📜️journal/🟦️.ts"),import("../../🏡️resident/⌨️command/🟨️.mjs")]);
  return (await rustManifestIndexV1({root,file:machinePathV1(root,".cache","land","cargo-manifests.json"),journal:connectChangeJournalV1(root,input.environment),coverage:RESIDENT_EXCLUDES_V1,...signal?{signal}:{}})).manifests;
 };
 let older:readonly LandGapV1[]=[];
 const checks:readonly Readonly<{id:"tool"|"imports"|"manifests";run:(bound:AbortSignal)=>Promise<readonly LandGapV1[]>}>[]=[
  {id:"tool",run:async bound=>landToolGapsV1({root,language,changeset,signal:bound},ports.tool??(async run=>(await import("../../../../🤝️shared-worktree/🧩️change-group/🧰️tool-check/🏃️run/🟦️.ts")).runToolCheckV1(run)))},
  {id:"imports",run:async bound=>{const report=await landImportGapsV1({root,changeset,rules:rules.imports,signal:bound,now:now()});older=report.older;return report.blocking;}},
  {id:"manifests",run:bound=>landManifestGapsV1(root,listed,rules.manifests,bound)}
 ];
 const found=await Promise.all(checks.map(async check=>{
  const begin=now(),name=say(language,`check.${check.id}`),seconds=()=>Math.round((now()-begin)/100)/10,limit=AbortSignal.timeout(rules.deadlineMilliseconds),bound=signal===undefined?limit:AbortSignal.any([signal,limit]);
  const speaking=setInterval(()=>notice(say(language,"running",{check:name,seconds:seconds()})),rules.progressMilliseconds);
  try{
   const gaps=await Promise.race([check.run(bound),new Promise<never>((_accept,refuse)=>bound.addEventListener("abort",()=>refuse(bound.reason),{once:true}))]);
   notice(say(language,gaps.length?"gaps":"passed",{check:name,count:gaps.length,seconds:seconds()}));
   return gaps;
  }catch(error){
   signal?.throwIfAborted();
   notice(say(language,"not-run",{check:name,seconds:seconds(),reason:String((error as Error)?.message??error).slice(0,200)}));
   return [];
  }finally{clearInterval(speaking);}
 }));
 const unjudged=older.filter(gap=>!landGapClosedV1(gap,changeset.entries,changeset.bytes)),named=(gap:LandGapV1)=>gap.file+" -> "+gap.specifier;
 if(unjudged.length>0){
  let log=input.log??"-";
  if(input.log!==undefined)try{mkdirSync(dirname(input.log),{recursive:true});writeFileSync(input.log,unjudged.map(named).join("\n")+"\n");}catch(error){log=String((error as Error).message);}
  notice(say(language,"older",{count:unjudged.length,names:unjudged.slice(0,rules.imports.named).map(named).join("; "),log}));
 }
 const open:string[]=[];
 for(const gap of found.flat()){
  const line=gap.line??say(language,"missing",{file:gap.file,target:gap.target});
  if(gap.kind==="tool"&&gap.specifier==="closed"||landGapClosedV1(gap,changeset.entries,changeset.bytes))notice(say(language,"closed",{gap:line}));
  else open.push(line);
 }
 for(const line of open)notice(line);
 return open.length===0?[]:[...open,say(language,"ended",{count:open.length})];
}

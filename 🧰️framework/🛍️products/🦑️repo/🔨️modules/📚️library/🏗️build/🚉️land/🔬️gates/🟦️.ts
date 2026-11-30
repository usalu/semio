import {spawn} from "node:child_process";
import {constants,copyFileSync,cpSync,existsSync,lstatSync,mkdirSync,readFileSync,readdirSync,realpathSync,rmSync,statSync,symlinkSync,unlinkSync,writeFileSync} from "node:fs";
import {dirname,isAbsolute,join,normalize,relative,resolve} from "node:path";
import {readTypecheckPolicyV1,resolveTypecheckPathsV1,renderTypecheckResultV1,runTypecheckV1,typecheckCacheDirectoryV1,typecheckImportersV1,type TypecheckPolicyV1} from "../../🔬️typecheck/🟦️.ts";
import {readTestFilePolicyV1,readTestFileTablesV1} from "../../🔬️test-file/🟦️.ts";
import {selectAffectedTestsV1} from "../../🔬️test-file/🎯️affected/🟦️.ts";
import {MACHINE_STATE_PROTOCOL_V1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {readLandPolicyV1,type LandChangesetV1,type LandPolicyV1} from "../🟦️.ts";
import {landCopyInputsV1} from "../📥️inputs/🟦️.ts";
import {landTextV1,refuseLandV1,type LandLanguageV1,type LandTextKeyV1} from "../📖️texts/🟦️.ts";
import type {LandRemoteOutcomeV1,LandRemotePortV1} from "../🛰️remote/🟦️.ts";
import type {LandRecheckScopeV1} from "../🔁️recheck/🟦️.ts";
import {landSuiteLawReasonsV1,type LandSuiteLawReasonV1} from "../⚖️suite-law/🟦️.ts";

/** 🔑️ The text of each reason the suite laws are selected. */
const LAW_REASON_KEYS={table:"law.reason.table","test-added":"law.reason.test-added","test-removed":"law.reason.test-removed","test-changed":"law.reason.test-changed"} as const satisfies Record<LandSuiteLawReasonV1,LandTextKeyV1>;

/** 🚦️ The checks of a landing in the order they run. */
export type LandGateIdV1="debug-lines"|"dangling-imports"|"limits"|"typecheck"|"rust"|"suite-law"|"tests"|"bench";
/** 📍️ Where a gate ran: on a fleet worker (`detail` names it) or on this machine (`detail` names why no worker verified it, empty when none was asked). */
export type LandRanV1=Readonly<{kind:"fleet"|"local";detail:string}>;
/** 🧾️ The verdict of one check. */
export type LandGateRowV1=Readonly<{id:LandGateIdV1;status:"passed"|"failed"|"skipped"|"unverified";seconds:number;detail:readonly string[];notVerified?:readonly string[];ran?:LandRanV1}>;
/** 🧪️ The outcome of a test run: the lines to show and, per failing file, the names of its failing tests (empty when the file failed without naming one, then `detail` holds the tail of its output). `bound` marks a failure caused by the live workspace binding of the file. */
export type LandTestFailureV1=Readonly<{file:string;names:readonly string[];detail:string;bound?:boolean}>;
/** 🙈️ A test file that was not verified: its declared needs are unmet on the machine that ran it (`missing` says which), so it neither passed nor failed. */
export type LandNotVerifiedV1=Readonly<{file:string;missing:string}>;
/** ⏱️ A test file stopped after waiting for a capacity grant longer than the declared bound; `holder` is the wait line it printed (who it was waiting behind). */
export type LandExpiredV1=Readonly<{file:string;holder:string}>;
export type LandTestOutcomeV1=Readonly<{passed:boolean;lines:readonly string[];failures?:readonly LandTestFailureV1[];notVerified?:readonly LandNotVerifiedV1[];expired?:readonly LandExpiredV1[];ran?:LandRanV1}>;

/** 🔌️ The seams of the checks; tests replace them, the defaults run the real tools against the overlay. */
export type LandGatePortsV1=Readonly<{
 clone?:(source:string,target:string,signal?:AbortSignal)=>Promise<void>;
 typecheck?:(overlay:string,paths:readonly string[],language:LandLanguageV1,signal?:AbortSignal)=>Promise<Readonly<{passed:boolean;lines:readonly string[]}>>;
 rust?:(request:Readonly<{root:string;overlay:string;changeset:LandChangesetV1;language:LandLanguageV1;crates:readonly string[];notice:(line:string)=>void;environment?:NodeJS.ProcessEnv;signal?:AbortSignal}>)=>Promise<Readonly<{passed:boolean;lines:readonly string[];unverified?:boolean}>>;
 tests?:(request:Readonly<{overlay:string;files:readonly string[];state?:string;signal?:AbortSignal}>)=>Promise<LandTestOutcomeV1>;
 bench?:(request:Readonly<{root:string;signal?:AbortSignal}>)=>Promise<Readonly<{passed:boolean;lines:readonly string[]}>>;
 remote?:LandRemotePortV1;
 remove?:(path:string)=>void;sleep?:(milliseconds:number,signal?:AbortSignal)=>Promise<void>;
 affected?:(request:Readonly<{overlay:string;paths:readonly string[]}>)=>Promise<readonly string[]>;
 deferred?:string[];notice?:(line:string)=>void;now?:()=>number;signal?:AbortSignal;environment?:NodeJS.ProcessEnv;
}>;

const EXTENSIONS=[".ts",".tsx",".mts",".cts",".mjs",".cjs",".js"],SKIPPED=new Set(["node_modules","dist","target",".cache","🤖️generated","🗑️generated"]);
const REGEX_PRECEDERS=new Set([..."(,=:[!&|?{};+-*%<>~^","return","typeof","case","do","else","in","of","void","delete","throw","new","yield","await"]);
type TokenV1=readonly ["str"|"word"|"punct"|"num",string];
const isWordStart=(c:string):boolean=>/[\p{L}_$]/u.test(c)||c.charCodeAt(0)>127,isWordPart=(c:string):boolean=>/[\p{L}\p{N}_$]/u.test(c)||c.charCodeAt(0)>127;

/** 🔤️ Tokenizes a TypeScript or JavaScript source into words, punctuation and string literals (a template literal without substitutions is a string literal, so `import(`../x.ts`)` is seen); comments, template text with substitutions and regular expressions are skipped, so fixtures and `toContain("import …")` never count as imports. */
export function landScanV1(text:string):readonly TokenV1[]{
 const n=text.length,out:TokenV1[]=[],braces:string[]=[];let i=0;
 const template=(resume=false):"expr"|undefined=>{
  if(!resume)i++;
  while(i<n){const c=text[i]!;if(c==="\\")i+=2;else if(c==="`"){i++;return undefined;}else if(c==="$"&&text[i+1]==="{"){i+=2;braces.push("t");return "expr";}else i++;}
  return undefined;
 };
 const regexAllowed=():boolean=>{if(!out.length)return true;const [kind,value]=out[out.length-1]!;if(kind==="str"||kind==="num")return false;if(kind==="word")return REGEX_PRECEDERS.has(value);return ![")","]","}"].includes(value);};
 while(i<n){
  const c=text[i]!;
  if(" \t\r\n".includes(c))i++;
  else if(text.startsWith("//",i)){const j=text.indexOf("\n",i);i=j<0?n:j;}
  else if(text.startsWith("/*",i)){const j=text.indexOf("*/",i+2);i=j<0?n:j+2;}
  else if(c==="\""||c==="'"){let j=i+1;while(j<n&&text[j]!==c&&text[j]!=="\n")j+=text[j]==="\\"?2:1;out.push(["str",decode(text.slice(i+1,j))]);i=j+1;}
  else if(c==="`"){const begin=i+1;if(template()==="expr")out.push(["punct","${"]);else if(text[i-1]==="`"&&i-1>=begin)out.push(["str",decode(text.slice(begin,i-1))]);}
  else if(c==="{"){braces.push("b");out.push(["punct",c]);i++;}
  else if(c==="}"){if(braces.length&&braces.pop()==="t"){out.push(["punct","}"]);i++;if(template(true)==="expr")out.push(["punct","${"]);}else{out.push(["punct",c]);i++;}}
  else if(c==="/"&&regexAllowed()){let j=i+1,inClass=false;while(j<n&&text[j]!=="\n"){if(text[j]==="\\"){j+=2;continue;}if(text[j]==="[")inClass=true;else if(text[j]==="]")inClass=false;else if(text[j]==="/"&&!inClass)break;j++;}i=j+1;while(i<n&&/\p{L}/u.test(text[i]!))i++;out.push(["num","regex"]);}
  else if(isWordStart(c)){let j=i;while(j<n&&isWordPart(text[j]!))j++;out.push(["word",text.slice(i,j)]);i=j;}
  else if(c>="0"&&c<="9"){let j=i;while(j<n&&(/[\p{L}\p{N}]/u.test(text[j]!)||text[j]==="."||text[j]==="_"))j++;out.push(["num",text.slice(i,j)]);i=j;}
  else{out.push(["punct",c]);i++;}
 }
 return out;
}
const decode=(value:string):string=>value.includes("\\")?value.replace(/\\u\{([0-9a-fA-F]+)\}|\\u([0-9a-fA-F]{4})|\\x([0-9a-fA-F]{2})|\\([\s\S])/gu,(_all,brace,unit,byte,char)=>{const code=brace??unit??byte;return code?String.fromCodePoint(parseInt(code,16)):char==="n"?"\n":char==="t"?"\t":char;}):value;

/** 🔗️ The relative module specifiers a source really imports (static import, export-from, dynamic `import()`, `require()`); with `bare` every specifier, package names and aliases included. */
export function landSpecifiersV1(text:string,bare:boolean=false):readonly string[]{
 const tokens=landScanV1(text),found:string[]=[];
 tokens.forEach(([kind,value],index)=>{
  if(kind!=="str"||!(bare||value.startsWith("./")||value.startsWith("../")))return;
  const before=tokens.slice(Math.max(0,index-3),index).map(row=>row[1]),last=before[before.length-1];
  if(last==="from"||last==="import"||(before[before.length-2]==="import"&&last==="(")||(before[before.length-2]==="require"&&last==="(")){if(before[before.length-2]===".")return;found.push(value);}
 });
 return found;
}

/** 🧭️ The existing file a relative module specifier names from a directory (an extension swap `.js` to `.ts`, an added extension or an index file), `undefined` when none exists. */
export function landResolveSpecifierV1(directory:string,specifier:string):string|undefined{
 const base=normalize(join(directory,specifier.split("?")[0]!.split("#")[0]!));
 if(existsSync(base)&&statSync(base).isFile())return base;
 const extension=/\.[^./]+$/u.exec(base)?.[0]??"",stem=extension?base.slice(0,-extension.length):base,swaps:Record<string,readonly string[]>={".js":[".ts",".tsx",".mts"],".mjs":[".mts",".ts"],".cjs":[".cts"],".jsx":[".tsx"]};
 const swapped=(swaps[extension]??[]).map(swap=>stem+swap).find(existsSync);
 if(swapped!==undefined)return swapped;
 const found=[...EXTENSIONS,".json",".d.ts",".d.mts"].flatMap(suffix=>[base+suffix,join(base,"index"+suffix)]).find(path=>existsSync(path)&&statSync(path).isFile());
 return found??(existsSync(base)?base:undefined);
}
const resolves=(directory:string,specifier:string):boolean=>landResolveSpecifierV1(directory,specifier)!==undefined;

/** 🔎️ Lists the relative imports of the given files (checkout-relative) that resolve to no existing file under the root. */
export function landDanglingImportsV1(root:string,files:readonly string[]):readonly Readonly<{file:string;specifier:string}>[]{
 const rows:{file:string;specifier:string}[]=[];
 for(const file of files){
  const path=resolve(root,file);
  if(!existsSync(path)||!EXTENSIONS.some(extension=>file.endsWith(extension))||file.endsWith(".d.ts"))continue;
  for(const specifier of landSpecifiersV1(readFileSync(path,"utf8")))if(!resolves(dirname(path),specifier))rows.push({file,specifier});
 }
 return Object.freeze(rows);
}

const spawnWait=(command:string,args:readonly string[],options:Readonly<{cwd?:string;signal?:AbortSignal;environment?:NodeJS.ProcessEnv}>):Promise<Readonly<{status:number|null;output:string}>>=>new Promise((finish,fail)=>{
 const child=spawn(command,[...args],{cwd:options.cwd,stdio:["ignore","pipe","pipe"],signal:options.signal,env:options.environment??process.env,windowsHide:true});
 let output="";
 child.stdout.on("data",chunk=>{output+=chunk;});child.stderr.on("data",chunk=>{output+=chunk;});
 child.on("error",fail);child.on("close",status=>finish({status,output}));
});

/** 🪞️ Clones a tree copy-on-write where the file system can (APFS `cp -c`, reflink `cp`), else copies it. */
export async function landCloneTreeV1(source:string,target:string,signal?:AbortSignal,platform:string=process.platform):Promise<void>{
 mkdirSync(dirname(target),{recursive:true});
 try{
  const run=platform==="darwin"?await spawnWait("cp",["-cR",source,target],{signal}):platform==="linux"?await spawnWait("cp",["-a","--reflink=auto",source,target],{signal}):{status:1,output:""};
  if(run.status===0)return;
 }catch(error){if(signal?.aborted)throw error;}
 rmSync(target,{recursive:true,force:true});
 cpSync(source,target,{recursive:true,mode:constants.COPYFILE_FICLONE,verbatimSymlinks:true});
}

/** 🧹️ Removes a scratch overlay and tolerates a late child: a mounted image still being detached or a test process still closing its files holds a folder busy for a moment, so a refusal whose code the policy lists is tried again after a pause and the last refusal is returned, never thrown, so that a verdict that is already known is never lost to the cleanup; undefined when the overlay is gone.
 * @see ../🔣️.json the declared attempts, pause and codes */
export async function landRemoveOverlayV1(overlay:string,ports:LandGatePortsV1={},limits:LandPolicyV1=readLandPolicyV1()):Promise<string|undefined>{
 const remove=ports.remove??((path:string)=>rmSync(path,{recursive:true,force:true})),sleep=ports.sleep??landPauseV1,rule=limits.overlay.removal;
 let last="";
 for(let attempt=1;attempt<=rule.attempts;attempt++){
  try{remove(overlay);return undefined;}catch(error){last=(error as NodeJS.ErrnoException).code??"EUNKNOWN";if(!rule.retryCodes.includes(last)||attempt===rule.attempts)return last;}
  try{await sleep(rule.retryMilliseconds,ports.signal);}catch{return last;}
 }
 return last;
}

/** 🗂️ The folder of the scratch overlay of one lane below the short overlay base: stable per checkout and lane so the compiler's incremental state survives between runs. */
export const landOverlayRootV1=(overlayBase:string,lane:string):string=>join(overlayBase,lane.replace(/[^A-Za-z0-9._-]+/gu,"-").replace(/^[^A-Za-z0-9]+/u,"")||"lane");

/** 🔗️ Binds the dependencies of an overlay (or of one folder of it, `folder`, which holds its own `node_modules` generation) to the overlay itself: `node_modules` becomes a real folder (an unmanaged namespace, which the launcher accepts for any root, where a link to the managed generation names only the live checkout as its Source) whose entries are the links of the live generation, except the workspace packages, which point to their folder inside the overlay, so a module imported by package name is the overlay's copy and never the live one (a workspace package of any cloned top folder, not only of the declared roots, because the generations of `✏️s` and `🌎️hub` link packages of all three); a link already at `node_modules` (a cloned one, or one a dependency install made) is replaced and never followed, because a write through it would rewrite the links of the generation the live checkout shares. */
export function landBindDependenciesV1(root:string,overlay:string,limits:LandPolicyV1=readLandPolicyV1(),folder:string=""):void{
 const realRoot=realpathSync(root),source=realpathSync(join(root,folder,"node_modules")),target=join(overlay,folder,"node_modules"),inside=(path:string):string|undefined=>{
  const offset=relative(realRoot,path),name=offset.split(/[\\/]/u)[0]!;
  if(offset===""||offset.startsWith("..")||isAbsolute(offset)||name==="node_modules"||(limits.overlay.mirrors as Record<string,number>)[name]!==undefined)return undefined;
  const mapped=join(overlay,offset);return existsSync(mapped)?mapped:undefined;
 },bind=(from:string,to:string):void=>{
  const real=realpathSync(from);symlinkSync(inside(real)??real,to,"junction");
 };
 if(lstatSync(target,{throwIfNoEntry:false})?.isSymbolicLink())unlinkSync(target);
 mkdirSync(target,{recursive:true});
 for(const entry of readdirSync(source,{withFileTypes:true})){
  const from=join(source,entry.name),to=join(target,entry.name);
  if(entry.name.startsWith("@")&&statSync(from).isDirectory()){
   mkdirSync(to,{recursive:true});
   for(const child of readdirSync(from))try{bind(join(from,child),join(to,child));}catch{}
  }else try{bind(from,to);}catch{}
 }
}

/** 🪞️ Mirrors the first `depth` levels of a live folder as real folders whose other entries are links to the live ones: the storage laws refuse a symbolic link among the ancestors of a cache partition. */
export function landMirrorDirectoriesV1(source:string,target:string,depth:number):void{
 mkdirSync(target,{recursive:true});
 for(const entry of readdirSync(source,{withFileTypes:true})){
  const from=join(source,entry.name),to=join(target,entry.name);
  if(depth>1&&entry.isDirectory())landMirrorDirectoriesV1(from,to,depth-1);else symlinkSync(from,to,"junction");
 }
}

/** 📜️ Gives every top-level folder of the live tree that the overlay does not hold (other Cargo workspaces and packages outside the cloned roots) its own manifests and locks, and every project manifest the owner registry of the root names inside such a folder, so a law that reads `<folder>/Cargo.toml` or a declared owner finds the same file as on the live tree; the folders stay otherwise empty. */
export function landManifestFoldersV1(root:string,overlay:string,limits:LandPolicyV1=readLandPolicyV1()):void{
 const held=new Set(readdirSync(overlay));
 for(const entry of readdirSync(root,{withFileTypes:true})){
  if(!entry.isDirectory()||existsSync(join(overlay,entry.name))||limits.refusedSegments.includes(entry.name))continue;
  const files=limits.overlay.manifestFiles.filter(name=>existsSync(join(root,entry.name,name)));
  if(!files.length)continue;
  mkdirSync(join(overlay,entry.name));
  for(const name of files)copyFileSync(join(root,entry.name,name),join(overlay,entry.name,name),constants.COPYFILE_FICLONE);
 }
 let owners:readonly {readonly manifest?:string}[]=[];
 try{owners=JSON.parse(readFileSync(join(root,limits.overlay.ownerRegistry),"utf8")).owners??[];}catch{}
 for(const owner of owners){
  const manifest=owner.manifest??"",top=manifest.split("/")[0]??"";
  if(!manifest.includes("/")||held.has(top)||limits.refusedSegments.includes(top)||manifest.split("/").includes("..")||!existsSync(join(root,manifest))||existsSync(join(overlay,manifest)))continue;
  mkdirSync(dirname(join(overlay,manifest)),{recursive:true});
  copyFileSync(join(root,manifest),join(overlay,manifest),constants.COPYFILE_FICLONE);
 }
}

/** 🔗️ Binds the `node_modules` of every top folder of an overlay that still links the generation of the live checkout (a cloned `🌎️hub`, a rust root) to the overlay, so a package of the overlay that imports a workspace package by name reaches the overlay's copy: a resolver reports real paths, and a path of the live checkout is outside the overlay, which the Cargo preparation custody refuses. */
export function landBindNestedDependenciesV1(root:string,overlay:string,limits:LandPolicyV1=readLandPolicyV1()):void{
 for(const entry of readdirSync(overlay,{withFileTypes:true}))if(entry.isDirectory()&&entry.name!=="node_modules"&&lstatSync(join(overlay,entry.name,"node_modules"),{throwIfNoEntry:false})?.isSymbolicLink()&&existsSync(join(root,entry.name,"node_modules")))landBindDependenciesV1(root,overlay,limits,entry.name);
}

/** 🔗️ Links what an overlay (or a source snapshot) shares with the live tree: the root files it lacks, the dependency folder bound to the overlay, the mirrored cache folders, the heavy members of the Rust roots, the other declared links and the declared inputs; whatever already exists is kept, so the call is repeatable. */
export async function landLinkWorkspaceV1(root:string,overlay:string,clone:(source:string,target:string,signal?:AbortSignal)=>Promise<void>=landCloneTreeV1,signal?:AbortSignal,limits:LandPolicyV1=readLandPolicyV1()):Promise<void>{
 const rootFiles=limits.overlay.rootFiles.includes("*")?readdirSync(root,{withFileTypes:true}).filter(entry=>entry.isFile()).map(entry=>entry.name):limits.overlay.rootFiles;
 for(const name of rootFiles)if(existsSync(join(root,name))&&!existsSync(join(overlay,name)))copyFileSync(join(root,name),join(overlay,name),constants.COPYFILE_FICLONE);
 for(const name of limits.overlay.links)if(existsSync(join(root,name))&&!existsSync(join(overlay,name))){
  if(name==="node_modules")landBindDependenciesV1(root,overlay,limits);
  else if((limits.overlay.mirrors as Record<string,number>)[name]!==undefined)landMirrorDirectoriesV1(realpathSync(join(root,name)),join(overlay,name),(limits.overlay.mirrors as Record<string,number>)[name]!);
  else if(limits.overlay.rustRoots.includes(name)&&statSync(join(root,name)).isDirectory()){mkdirSync(join(overlay,name));for(const child of readdirSync(join(root,name))){const from=join(realpathSync(join(root,name)),child);if(limits.overlay.heavyMembers.includes(child))symlinkSync(from,join(overlay,name,child),"junction");else if(statSync(from).isDirectory())await clone(from,join(overlay,name,child),signal);else copyFileSync(from,join(overlay,name,child),constants.COPYFILE_FICLONE);}}
  else symlinkSync(realpathSync(join(root,name)),join(overlay,name),"junction");
 }
 landManifestFoldersV1(root,overlay,limits);
 await landCopyInputsV1(root,overlay,limits.overlay.inputs,clone,signal);
 for(const name of limits.overlay.rustRoots)if(existsSync(join(overlay,name))&&existsSync(join(root,name)))for(const child of limits.overlay.heavyMembers)if(existsSync(join(root,name,child))&&!existsSync(join(overlay,name,child)))symlinkSync(join(realpathSync(join(root,name)),child),join(overlay,name,child),"junction");
 landBindNestedDependenciesV1(root,overlay,limits);
}

/** 🧱️ Builds the scratch overlay of the live tree (a Rust root that is not staged is a real folder: its small members are cloned, its heavy members linked, because the source capture refuses a symbolic link inside it): the clone of the declared roots (and the top folder of every staged path), the root files, the dependency links, then the staged writes and deletes. The live tree is only read. */
export async function landBuildOverlayV1(root:string,overlay:string,changeset:LandChangesetV1,ports:LandGatePortsV1={},limits:LandPolicyV1=readLandPolicyV1()):Promise<void>{
 const clone=ports.clone??landCloneTreeV1,top=new Set<string>(limits.overlay.roots),rust=changeset.entries.some(entry=>limits.gates.rustExtensions.some(extension=>entry.path.endsWith(extension)));
 const staged=new Set(changeset.entries.map(entry=>entry.path.split("/")[0]!));
 for(const name of staged)top.add(name);
 if(rust)for(const name of limits.overlay.rustRoots){top.add(name);staged.add(name);}
 const stuck=await landRemoveOverlayV1(overlay,ports,limits);
 if(stuck!==undefined)throw refuseLandV1("refused","overlay.stuck",{directory:overlay,code:stuck});
 mkdirSync(overlay,{recursive:true});
 for(const name of [...top].sort()){
  if(limits.overlay.links.includes(name)&&!staged.has(name))continue;
  if(ports.signal?.aborted)throw refuseLandV1("cancelled","cancelled");
  const source=join(root,name);
  if(existsSync(source)&&statSync(source).isDirectory())await clone(source,join(overlay,name),ports.signal);
  else if(existsSync(source))copyFileSync(source,join(overlay,name));
 }
 await landLinkWorkspaceV1(root,overlay,clone,ports.signal,limits);
 for(const entry of changeset.entries){
  const path=resolve(overlay,entry.path);
  if(entry.op==="write"){mkdirSync(dirname(path),{recursive:true});writeFileSync(path,changeset.bytes.get(entry.path)!);}else rmSync(path,{force:true});
 }
}

const isScript=(path:string,limits:LandPolicyV1):boolean=>limits.gates.scriptExtensions.some(extension=>path.endsWith(extension));
const keyOf=(file:string):string=>file.replace(/(?:\.d\.mts|\.mts|\.mjs|\.tsx|\.ts|\.js|\.jsx|\.cjs|\.cts)$/u,"");

/** 📐️ The type-check policy of an overlay: the declared scan roots when the overlay holds them, else the cloned roots, so importers are found wherever the overlay was cloned. */
export function landTypecheckPolicyV1(overlay:string,limits:LandPolicyV1=readLandPolicyV1()):TypecheckPolicyV1{
 const base=readTypecheckPolicyV1();
 return base.scanRoots.some(scan=>existsSync(join(overlay,scan)))?base:{...base,scanRoots:[...limits.overlay.roots]};
}

/** 🧭️ The scripts a changeset puts under check: every written script plus the importers of every deleted one. */
export function landCheckedScriptsV1(overlay:string,changeset:LandChangesetV1,cacheDirectory:string,limits:LandPolicyV1=readLandPolicyV1()):readonly string[]{
 const written=changeset.entries.filter(entry=>entry.op==="write"&&isScript(entry.path,limits)).map(entry=>entry.path),removed=changeset.entries.filter(entry=>entry.op==="delete"&&isScript(entry.path,limits)).map(entry=>entry.path);
 const importers=removed.length?typecheckImportersV1(overlay,removed.map(keyOf),cacheDirectory,landTypecheckPolicyV1(overlay,limits)).filter(file=>existsSync(resolve(overlay,file))):[];
 return Object.freeze([...new Set([...written,...importers])].sort());
}

/** 🦀️ The crate names whose sources or manifests a changeset touches: the nearest `Cargo.toml` with a `[package]` name above each path. */
export function landTouchedCratesV1(overlay:string,changeset:LandChangesetV1,limits:LandPolicyV1=readLandPolicyV1()):readonly string[]{
 const crates=new Set<string>();
 for(const entry of changeset.entries){
  if(!limits.gates.rustExtensions.some(extension=>entry.path.endsWith(extension)))continue;
  for(let directory=dirname(entry.path);directory!=="."&&directory!=="";directory=dirname(directory)){
   const manifest=join(overlay,directory,"Cargo.toml");
   if(!existsSync(manifest))continue;
   const name=/^\s*\[package\][^[]*?\bname\s*=\s*"([^"]+)"/mu.exec(readFileSync(manifest,"utf8"))?.[1];
   if(name){crates.add(name);break;}
  }
 }
 return Object.freeze([...crates].sort());
}

/** 🧪️ The declared tests of the touched members: a written test file itself, the `🧪️tests/🟦️.ts` entry beside a written test fixture, else the `🧪️tests/🟦️.ts` entry of the nearest member above every other touched path. */
export function landDeclaredTestsV1(overlay:string,changeset:LandChangesetV1):readonly string[]{
 const tests=new Set<string>();
 for(const entry of changeset.entries){
  if(entry.op!=="write")continue;
  if(entry.path.includes("/🧪️tests/")&&entry.path.endsWith(".ts")){tests.add(entry.path);continue;}
  if(entry.path.includes("/🧪️tests/")){const entryTest=entry.path.slice(0,entry.path.indexOf("/🧪️tests/"))+"/🧪️tests/🟦️.ts";if(existsSync(join(overlay,entryTest)))tests.add(entryTest);continue;}
  for(let directory=dirname(entry.path);directory!=="."&&directory!=="";directory=dirname(directory)){
   const file=join(directory,"🧪️tests","🟦️.ts");
   if(existsSync(join(overlay,file))){tests.add(file.split("\\").join("/"));break;}
  }
 }
 return Object.freeze([...tests].sort());
}

/** 🎯️ The test files the changed paths of a changeset affect, selected through the import graph and the suite tables of the overlay (the same selection as `repo test-file --affected`): a leaf module selects its importing tests, a widely imported module the declared suite that owns it. */
export const landAffectedTestsV1:NonNullable<LandGatePortsV1["affected"]>=request=>selectAffectedTestsV1(request.overlay,request.paths,readTestFileTablesV1(request.overlay),readTestFilePolicyV1()).then(selection=>selection.tests);

/** ⚙️ The default type check: `repo typecheck` of the checked scripts and their importers in the overlay. */
export const landTypecheckV1:NonNullable<LandGatePortsV1["typecheck"]>=async(overlay,paths,language,signal)=>{
 const real=realpathSync(overlay),rules=landTypecheckPolicyV1(real),touched=resolveTypecheckPathsV1(real,real,paths,rules),result=await runTypecheckV1(real,touched,{paths,json:false,dryRun:false,noImporters:false,allErrors:false,declarations:false,language},language,{cacheDirectory:typecheckCacheDirectoryV1(real),signal},rules);
 return {passed:result.status==="passed",lines:renderTypecheckResultV1(result,language).split("\n")};
};

/** 🐞️ The temporary debug lines a changeset writes under the checked roots: the lines of every written file below an area root that carry the marker. Scoped to the changeset, so a peer's in-flight line elsewhere never blocks a landing. */
export function landDebugLinesV1(changeset:LandChangesetV1,limits:LandPolicyV1=readLandPolicyV1()):readonly Readonly<{file:string;line:number}>[]{
 const rows:{file:string;line:number}[]=[],decoder=new TextDecoder();
 for(const entry of changeset.entries){
  const bytes=changeset.bytes.get(entry.path);
  if(entry.op!=="write"||bytes===undefined||(limits.gates.debugAllowPaths as readonly string[]).includes(entry.path)||!limits.areas.some(rule=>entry.path.startsWith(rule.prefix+"/")))continue;
  decoder.decode(bytes).split("\n").forEach((line,index)=>{if(line.includes(limits.gates.debugMarker))rows.push({file:entry.path,line:index+1});});
 }
 return Object.freeze(rows);
}

/** ⚙️ The default latency check: `repo bench latency --strict` on the live checkout (the budgets measure the installed commands, not the overlay). */
export const landBenchV1:NonNullable<LandGatePortsV1["bench"]>=async request=>{
 const run=await spawnWait(process.env.SEMIO_REPO_BINARY??"repo",[...readLandPolicyV1().gates.benchCommand],{cwd:request.root,signal:request.signal});
 return {passed:run.status===0,lines:run.output.split("\n").filter(line=>/breach|warn|over/iu.test(line)).slice(0,10)};
};

/** ⚙️ The default Rust check: the dependents scope of the changeset (`🦀️rust-change`) checked as `cargo check --tests` in groups on idle fleet workers with the changeset delta, in the overlay when no worker takes a group. A refusal goes on the broken board (author, crate, failing dependents), a passing landing takes its own refusal off again. */
export const landRustV1:NonNullable<LandGatePortsV1["rust"]>=async request=>{
 const [{rustGateV1},{rustPublishOutcomeV1}]=await Promise.all([import("../../🦀️rust-change/🚦️gate/🟦️.ts"),import("../../🦀️rust-change/🛡️guard/🟦️.ts")]);
 const environment=request.environment??process.env,result=await rustGateV1({root:request.root,overlay:request.overlay,changeset:request.changeset,language:request.language},{notice:request.notice,environment,...request.signal?{signal:request.signal}:{}});
 rustPublishOutcomeV1({root:request.root,environment,changeset:request.changeset,verdict:result.verdict,nowMs:Date.now()});
 return {passed:result.passed,lines:result.lines,unverified:result.unverified};
};

/** 🧾️ The names of the failing tests in a runner output: every `(fail) <name>` line, timing removed, each name once, sorted. */
export function landFailedTestNamesV1(output:string):readonly string[]{
 return Object.freeze([...new Set([...output.matchAll(/^\s*\(fail\) (.*?)(?: \[[\d.]+m?s\])?\s*$/gmu)].map(match=>match[1]!.trim()).filter(Boolean))].sort());
}

/** 🧪️ The lines and typed failures of one `repo test-file --json` document: a file whose declared needs are unmet is not verified (listed with what is missing, neither passed nor failed); every other file that did not pass names its failing tests, its status and the tail of its output. */
export function landTestRowsV1(result:unknown,limits:LandPolicyV1=readLandPolicyV1()):Readonly<{lines:readonly string[];failures:readonly LandTestFailureV1[];notVerified:readonly LandNotVerifiedV1[]}>{
 const lines:string[]=[],failures:LandTestFailureV1[]=[],notVerified:LandNotVerifiedV1[]=[];
 for(const row of (result as {files:readonly {file:string;status:string;error?:string;tail?:string;unverified?:readonly unknown[]}[]}).files)if(row.unverified!==undefined)notVerified.push({file:row.file,missing:row.error??""});
 else if(row.status!=="passed"){
  const output=(row.error??"")+"\n"+(row.tail??""),detail=row.status+" "+output.split("\n").filter(Boolean).slice(-6).join(" | ");
  lines.push(row.file+": "+detail);
  failures.push({file:row.file,names:landFailedTestNamesV1(output),detail,bound:limits.gates.workspaceBound.some(marker=>output.includes(marker))});
 }
 return {lines,failures,notVerified};
}

/** 👂️ Watches the lines written to stderr for a wait on a capacity grant: `waiting()` is the first wait line since the last admission (and when it was seen), or undefined while nothing waits. */
export function landTapWaitsV1(rule:LandPolicyV1["gates"]["grantWait"],now:()=>number=Date.now):Readonly<{waiting:()=>Readonly<{since:number;line:string}>|undefined;release:()=>void}>{
 const original=process.stderr.write.bind(process.stderr);let held:{since:number;line:string}|undefined;
 process.stderr.write=((chunk:string|Uint8Array,...rest:unknown[])=>{
  for(const line of String(chunk).split("\n")){
   if(rule.admitted.some(marker=>line.includes(marker)))held=undefined;
   else if(rule.waiting.some(marker=>line.includes(marker)))held={since:held?.since??now(),line:line.trim()};
  }
  return (original as (...values:unknown[])=>boolean)(chunk,...rest);
 }) as typeof process.stderr.write;
 return {waiting:()=>held,release:()=>{process.stderr.write=original;}};
}

/** 🔌️ The seams of the default test run; tests replace the command and the bound. */
export type LandTestSeamsV1=Readonly<{run?:typeof import("../../🔬️test-file/⌨️command/🟦️.ts").runTestFileCliV1;grantWaitMs?:number}>;

/** ⚙️ The default test run: `repo test-file --json` per file, in the overlay, with the checkout-test offload switched off (a worker would run the live copy of the files, not the overlay). A file that waits for a capacity grant for longer than the declared bound (`gates.grantWait.milliseconds`) is stopped with the wait it printed named, so a file that cannot get its grant never waits out the timeout of the runner (a running file is bounded by the runner only); a file whose declared needs this machine cannot meet is reported as not verified with the missing needs, and neither passes silently nor refuses the landing. */
export async function landTestFilesV1(request:Readonly<{overlay:string;files:readonly string[];state?:string;signal?:AbortSignal}>,seams:LandTestSeamsV1={}):Promise<LandTestOutcomeV1>{
 const run=seams.run??(await import("../../🔬️test-file/⌨️command/🟦️.ts")).runTestFileCliV1,policy=readLandPolicyV1(),real=realpathSync(request.overlay),bound=seams.grantWaitMs??policy.gates.grantWait.milliseconds;
 const name=MACHINE_STATE_PROTOCOL_V1.environment,saved=process.env[name];
 if(request.state!==undefined)process.env[name]=request.state;
 const lines:string[]=[],failures:LandTestFailureV1[]=[],notVerified:LandNotVerifiedV1[]=[],expired:LandExpiredV1[]=[];let red=false;
 try{
  for(const file of request.files){
   if(request.signal?.aborted)break;
   const out:string[]=[],tap=landTapWaitsV1(policy.gates.grantWait);let handle:ReturnType<typeof setInterval>|undefined;
   try{
    const stopped=new Promise<"expired">(accept=>{handle=setInterval(()=>{const held=tap.waiting();if(held!==undefined&&Date.now()-held.since>=bound)accept("expired");},Math.max(5,Math.min(1000,Math.floor(bound/4))));});
    const code=await Promise.race([run(real,["--json","--",file],{...process.env,...policy.gates.offloadEnvironment},line=>out.push(line),{directory:real}),stopped]);
    if(code==="expired"){expired.push({file,holder:tap.waiting()?.line??""});continue;}
    if(code!==0)red=true;
   }finally{clearInterval(handle);tap.release();}
   let rows:ReturnType<typeof landTestRowsV1>;
   try{rows=landTestRowsV1(JSON.parse(out.join("\n")),policy);}catch{rows={lines:out.slice(-6),failures:[],notVerified:[]};}
   lines.push(...rows.lines);failures.push(...rows.failures);notVerified.push(...rows.notVerified);
  }
 }finally{if(saved===undefined)delete process.env[name];else process.env[name]=saved;}
 return {passed:!red&&failures.length===0&&expired.length===0,lines,failures,notVerified,expired};
}

/** ⚙️ The default test run of the gates: the files one by one, each inside its bound (see `landTestFilesV1`). */
export const landTestsV1:NonNullable<LandGatePortsV1["tests"]>=request=>landTestFilesV1(request);

/** ⏳️ Sleeps for `milliseconds`; rejects at once when `signal` aborts. */
export const landPauseV1=(milliseconds:number,signal?:AbortSignal):Promise<void>=>new Promise((finish,fail)=>{
 if(signal?.aborted){fail(new Error("aborted"));return;}
 const timer=setTimeout(finish,milliseconds);
 signal?.addEventListener("abort",()=>{clearTimeout(timer);fail(new Error("aborted"));},{once:true});
});

/** 🚦️ Runs the checks of a landing against the overlay and returns one verdict per check; a check with nothing to look at is skipped, never passed. */
export async function landRunGatesV1(input:Readonly<{root:string;overlay:string;cacheDirectory:string;changeset:LandChangesetV1;language:LandLanguageV1;bench:boolean;scope?:LandRecheckScopeV1}>,ports:LandGatePortsV1={},limits:LandPolicyV1=readLandPolicyV1()):Promise<readonly LandGateRowV1[]>{
 const now=ports.now??Date.now,notice=ports.notice??(()=>{}),rows:LandGateRowV1[]=[],language=input.language,text=(key:LandTextKeyV1,values:Record<string,string|number>={})=>landTextV1(language,key,values),cut=(lines:readonly string[])=>lines.slice(0,20).map(line=>line.slice(0,limits.limits.diagnosticCharacters));
 const judge=async(outcome:LandTestOutcomeV1&Readonly<{unverified?:boolean}>):Promise<LandTestOutcomeV1&Readonly<{unverified?:boolean}>>=>{
  const notVerified=outcome.notVerified??[],expired=outcome.expired??[],shown=[...notVerified.map(row=>text("tests.not-verified",{file:row.file,missing:row.missing})),...expired.map(row=>text("tests.expired",{file:row.file,seconds:Math.round(limits.gates.grantWait.milliseconds/1000),holder:row.holder||"-"}))];
  if(outcome.passed||outcome.failures===undefined)return {...outcome,lines:[...shown,...outcome.lines]};
  const bound=outcome.failures.filter(row=>row.bound===true&&existsSync(join(input.root,row.file))&&ports.deferred!==undefined),fresh=outcome.failures.filter(row=>!bound.includes(row));
  for(const row of bound)ports.deferred!.push(row.file);
  const named=(row:LandTestFailureV1)=>row.names.length?text("tests.failed",{file:row.file,count:row.names.length,names:row.names.join("; ")}):text("tests.crashed",{file:row.file,detail:row.detail});
  return {passed:fresh.length===0&&expired.length===0&&bound.length>0,lines:[...shown,...bound.map(row=>text("tests.deferred",{file:row.file})),...fresh.map(named)],failures:fresh,notVerified,expired,...outcome.ran?{ran:outcome.ran}:{}};
 };
 const unverified=(error:unknown):boolean=>(error as {code?:string})?.code==="timeout";
 const timed=async(id:LandGateIdV1,skip:LandTextKeyV1|undefined,work:()=>Promise<{passed:boolean;lines:readonly string[];unverified?:boolean;notVerified?:readonly LandNotVerifiedV1[];ran?:LandRanV1}>,key:string=id):Promise<void>=>{
  if(ports.signal?.aborted)throw refuseLandV1("cancelled","cancelled");
  if(skip!==undefined){rows.push({id,status:"skipped",seconds:0,detail:[text(skip)]});notice(text("gate.skipped",{gate:id,reason:text(skip)}));return;}
  const before=input.scope?.previous.find(row=>row.id===id);
  if(input.scope!==undefined&&before!==undefined&&!input.scope.stale.has(key)){rows.push({...before,detail:[text("recheck.kept"),...before.detail.slice(0,19)]});notice(text("gate.skipped",{gate:id,reason:text("recheck.kept")}));return;}
  notice(text("progress.gate",{gate:id}));
  const begin=now();let outcome:{passed:boolean;lines:readonly string[];unverified?:boolean;notVerified?:readonly LandNotVerifiedV1[];ran?:LandRanV1};
  try{outcome=await work();}catch(error){if(ports.signal?.aborted)throw refuseLandV1("cancelled","cancelled");outcome={passed:false,lines:[String((error as Error).message??error)]};}
  const seconds=Math.round((now()-begin)/10)/100,files=outcome.notVerified?.map(row=>row.file)??[];
  rows.push({id,status:outcome.unverified?"unverified":outcome.passed?"passed":"failed",seconds,detail:cut(outcome.lines),...files.length?{notVerified:files}:{},...outcome.ran?{ran:outcome.ran}:{}});
  notice(outcome.unverified?text("gate.unverified",{gate:id,seconds,running:outcome.lines[0]??""}):text(outcome.passed?"gate.passed":"gate.failed",{gate:id,seconds}));
 };
 const fleet=(gate:Readonly<{kind:"typecheck"|"tests";paths:readonly string[]}>):Promise<LandRemoteOutcomeV1|undefined>=>ports.remote===undefined?Promise.resolve(undefined):(notice(text("remote.progress",{gate:gate.kind,files:gate.paths.length})),ports.remote({gate,changeset:input.changeset,language,notice,...ports.signal?{signal:ports.signal}:{}}).catch((error:unknown):LandRemoteOutcomeV1=>({kind:"unavailable",reason:"fault",detail:String((error as Error)?.message??error)})));
 const viaFleet=async(id:LandGateIdV1,gate:Readonly<{kind:"typecheck"|"tests";paths:readonly string[]}>,pending:Promise<LandRemoteOutcomeV1|undefined>,local:()=>Promise<LandTestOutcomeV1>):Promise<LandTestOutcomeV1&{unverified?:boolean}>=>{
  const verdict=(row:Extract<LandRemoteOutcomeV1,{kind:"verdict"}>):LandTestOutcomeV1=>({passed:row.passed,ran:{kind:"fleet",detail:row.worker},lines:[text("gate.remote",{gate:id,worker:row.worker,seconds:row.seconds}),...row.lines],...row.failures?{failures:row.failures}:{},...row.notVerified?.length?{notVerified:row.notVerified}:{}});
  let first=await pending;
  if(first?.kind==="verdict")return verdict(first);
  if(first!==undefined)notice(text("remote.local",{gate:id,reason:first.reason+": "+first.detail}));
  const ran:LandRanV1={kind:"local",detail:first?.reason??""};
  try{return {...await local(),ran};}catch(error){
   if(!unverified(error))throw error;
   if(first!==undefined){notice(text("remote.retry",{gate:id}));first=await fleet(gate);if(first?.kind==="verdict")return verdict(first);}
   return {passed:false,unverified:true,ran,lines:[gate.kind+": "+gate.paths.slice(0,3).join(", ")+(gate.paths.length>3?" +"+(gate.paths.length-3):""),String((error as Error).message??error)]};
  }
 };
 const state=join(realpathSync(input.root),".cache"),scripts=landCheckedScriptsV1(input.overlay,input.changeset,input.cacheDirectory,limits),crates=landTouchedCratesV1(input.overlay,input.changeset,limits),lawReasons=landSuiteLawReasonsV1(input.changeset.entries,limits.gates.suiteLaw),law=lawReasons.length>0;
 const limitPaths=input.changeset.entries.filter(entry=>entry.op==="write").map(entry=>entry.path);
 const declared=landDeclaredTestsV1(input.overlay,input.changeset);
 let affected:readonly string[]=[];
 if(limits.gates.affected)try{
  affected=(await (ports.affected??landAffectedTestsV1)({overlay:input.overlay,paths:input.changeset.entries.map(entry=>entry.path)})).filter(file=>!declared.includes(file));
  if(affected.length)notice(text("tests.affected",{count:affected.length}));
 }catch(error){notice(text("tests.affected-refused",{reason:String((error as Error).message??error).split("\n",1)[0]!.slice(0,limits.limits.diagnosticCharacters)}));}
 const all=[...declared,...affected],chosen=all.slice(0,limits.gates.maximumTests),wanted=(key:string,file?:string):boolean=>input.scope===undefined||input.scope.stale.has(file===undefined?key:"test:"+file);
 const typecheckGate={kind:"typecheck" as const,paths:scripts},lawGate={kind:"tests" as const,paths:limits.gates.suiteLaw.tests},testsGate={kind:"tests" as const,paths:chosen.filter(file=>wanted("tests",file))};
 const pendingTypecheck=scripts.length&&wanted("typecheck")?fleet(typecheckGate):Promise.resolve(undefined),pendingLaw=law&&wanted("suite-law")?fleet(lawGate):Promise.resolve(undefined),pendingTests=testsGate.paths.length?fleet(testsGate):Promise.resolve(undefined);
 const debugRoots=input.changeset.entries.some(entry=>entry.op==="write"&&limits.areas.some(rule=>entry.path.startsWith(rule.prefix+"/")));
 await timed("debug-lines",debugRoots?undefined:"skip.roots",async()=>{const found=landDebugLinesV1(input.changeset,limits);return {passed:!found.length,lines:found.map(row=>text("debug.row",{file:row.file,line:row.line}))};});
 await timed("dangling-imports",scripts.length?undefined:"skip.scripts",async()=>{const found=landDanglingImportsV1(input.overlay,scripts);return {passed:!found.length,lines:found.map(row=>text("dangling.row",{file:row.file,specifier:row.specifier}))};});
 await timed("limits",limitPaths.length?undefined:"skip.limits",async()=>{
  const {limitsCheckV1,limitsFormatV1}=await import("../../🚧️limits/🟦️.ts"),{journalMachineV1}=await import("../../📜️change-journal/🟦️.ts"),machine=journalMachineV1(input.root,ports.environment??process.env);
  const lines=limitsFormatV1(limitsCheckV1(input.overlay,limitPaths,{...machine===undefined?{}:{store:machine.store}}),language);
  for(const line of lines)notice(line);
  return {passed:true,lines};
 });
 await timed("typecheck",scripts.length?undefined:"skip.scripts",()=>viaFleet("typecheck",typecheckGate,pendingTypecheck,()=>(ports.typecheck??landTypecheckV1)(input.overlay,scripts,language,ports.signal)),"typecheck");
 await timed("rust",crates.length?undefined:"skip.rust",()=>(ports.rust??landRustV1)({root:input.root,overlay:input.overlay,changeset:input.changeset,language,crates,notice,...ports.environment?{environment:ports.environment}:{},signal:ports.signal}));
 if(law&&wanted("suite-law"))notice(text("law.selected",{reasons:lawReasons.map(reason=>text(LAW_REASON_KEYS[reason])).join(", ")}));
 await timed("suite-law",law?undefined:"skip.law",async()=>judge(await viaFleet("suite-law",lawGate,pendingLaw,()=>(ports.tests??landTestsV1)({overlay:input.overlay,state,files:limits.gates.suiteLaw.tests,signal:ports.signal}))));
 if(all.length>chosen.length)notice(text("tests.truncated",{count:all.length,maximum:limits.gates.maximumTests}));
 await timed("tests",chosen.length?undefined:"skip.tests",async()=>judge(await viaFleet("tests",testsGate,pendingTests,()=>(ports.tests??landTestsV1)({overlay:input.overlay,state,files:testsGate.paths,signal:ports.signal}))));
 await timed("bench",input.bench?undefined:"skip.bench",()=>(ports.bench??landBenchV1)({root:input.root,signal:ports.signal}));
 return Object.freeze(rows);
}

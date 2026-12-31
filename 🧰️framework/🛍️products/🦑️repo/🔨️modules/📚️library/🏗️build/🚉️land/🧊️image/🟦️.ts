import {createHash} from "node:crypto";
import {existsSync,lstatSync,readFileSync,realpathSync,statSync} from "node:fs";
import {dirname,isAbsolute,join,relative,resolve,sep} from "node:path";
import {fileURLToPath} from "node:url";
import policyFile from "./🔣️.json" with {type:"json"};
import {landSpecifiersV1} from "../🔭️scan/🟦️.ts";
import type {runLandCliV1 as landCommandV1} from "../⌨️command/🟦️.ts";
import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";

/** 📐️ The policy of the tool image as the schema declares it: the roots whose modules are captured, the loaders by extension, the capture bounds and the bilingual texts. @see ./🧬️schema/🔣️.json */
export type LandImagePolicyV1=typeof policyFile;
/** 📄️ One captured module: its root-relative path with `/` separators, the digest of its bytes and their count. */
export type LandImageFileV1=Readonly<{path:string;sha256:string;bytes:number}>;
/** 🧊️ What one capture holds: the closure of the entry modules below the roots, the digest that names it, whether two passes agreed, and the modules that did not parse. */
export type LandImageV1=Readonly<{version:1;root:string;digest:string;files:readonly LandImageFileV1[];bytes:number;settled:boolean;attempts:number;broken:readonly Readonly<{path:string;message:string}>[];milliseconds:number}>;
/** 🔌️ The seams of a capture; tests replace the clock, the waits, the resolution of package names and the syntax check. */
export type LandImagePortsV1=Readonly<{now?:()=>number;sleep?:(milliseconds:number)=>Promise<void>;resolveBare?:(specifier:string,from:string)=>string|undefined;syntax?:(text:string,loader:string)=>string|undefined;notice?:(line:string)=>void}>;
/** 🎛️ What a capture is asked: the workspace root, the entry modules (absolute) and the languages of the notices. */
export type LandImageRequestV1=Readonly<{root:string;entries:readonly string[];ports?:LandImagePortsV1;policy?:LandImagePolicyV1}>;
/** 🪪️ A capture that is installed: the image, the modules loaded from the live tree although they lie below a root, and the end of the installation. */
export type LandImageHandleV1=Readonly<{image:LandImageV1;unseen:()=>readonly string[];dispose:()=>void}>;

type EntryV1={path:string;absolute:string;stamp:string;bytes:Buffer;sha256:string;text:string;loader:string;dependencies:readonly string[];broken:string|undefined};
type ServedV1={readonly text:string;readonly loader:string;value?:unknown};
type CommandRestV1=Parameters<typeof landCommandV1> extends readonly [unknown,unknown,unknown,...infer Rest]?Rest:never;

const hex=(bytes:Uint8Array|string):string=>createHash("sha256").update(bytes).digest("hex");
const byBytes=(left:string,right:string):number=>Buffer.compare(Buffer.from(left),Buffer.from(right));
const posix=(path:string):string=>path.split(sep).join("/");
const extensionOf=(path:string):string=>{const at=path.lastIndexOf(".");return at<0||path.lastIndexOf("/")>at?"":path.slice(at);};

/** 🧮️ The digest that names an image: sha256 over the lines `path<TAB>sha256<LF>` sorted by the UTF-8 bytes of the path, so two machines that hold the same modules name the same image. Pure.
 * @see ./🧪️tests/🐍️.py the independent reading */
export function landImageDigestV1(files:readonly Pick<LandImageFileV1,"path"|"sha256">[]):string{
 return hex([...files].sort((left,right)=>byBytes(left.path,right.path)).map(row=>row.path+"\t"+row.sha256+"\n").join(""));
}

/** 🗣️ A bilingual notice line of the image: both languages, because the language of a landing is only decided by its arguments, which the image never reads. */
export function landImageTextV1(policy:LandImagePolicyV1,key:keyof LandImagePolicyV1["texts"],values:Readonly<Record<string,string|number>>={}):string{
 const fill=(text:string):string=>text.replace(/\{(\w+)\}/gu,(_all,name:string)=>String(values[name]??""));
 return fill(policy.texts[key].en)+" | "+fill(policy.texts[key].de);
}

const stampOf=(absolute:string):string=>{const facts=lstatSync(absolute,{bigint:true});return `${facts.size}:${facts.mtimeNs}:${facts.ctimeNs}:${facts.ino}`;};

function readStableV1(absolute:string,attempts:number):Readonly<{bytes:Buffer;stamp:string}>{
 for(let attempt=1;;attempt++){
  const before=stampOf(absolute),bytes=readFileSync(absolute);
  if(stampOf(absolute)===before)return {bytes,stamp:before};
  if(attempt>=attempts)throw refuseBuildV1("failed","land.implementation-source-changed-during-capture",{absolute:String(absolute)});
 }
}

const transpilers=new Map<string,Bun.Transpiler>();
const defaultSyntaxV1=(text:string,loader:string):string|undefined=>{
 try{
  if(loader==="json")JSON.parse(text);
  else{let transpiler=transpilers.get(loader);if(transpiler===undefined)transpilers.set(loader,transpiler=new Bun.Transpiler({loader:loader as "ts"|"tsx"|"js"}));transpiler.transformSync(text);}
  return undefined;
 }catch(error){return String((error as Error)?.message??error).split("\n")[0]!.slice(0,200);}
};

const defaultBareV1=(specifier:string,from:string):string|undefined=>{try{return Bun.resolveSync(specifier,dirname(from));}catch{return undefined;}};

function insideRootsV1(root:string,absolute:string,policy:LandImagePolicyV1):string|undefined{
 const path=posix(relative(root,absolute));
 if(path===""||path.startsWith("../")||isAbsolute(path))return undefined;
 const parts=path.split("/");
 if(!policy.roots.some(name=>parts[0]===name)||parts.slice(0,-1).some(part=>policy.skipDirectories.includes(part)))return undefined;
 return policy.loaders[extensionOf(path) as keyof typeof policy.loaders]===undefined?undefined:path;
}

/** 🧭️ The files a module path may stand for, in the order the policy resolves them: the path itself, with an extension, with the rewritten extension (`.js` to `.ts`), as a folder with an index file. Pure. */
export function landImageCandidatesV1(base:string,policy:LandImagePolicyV1=policyFile):readonly string[]{
 const rewrite=policy.resolution.rewrites[extensionOf(base) as keyof typeof policy.resolution.rewrites],stem=base.slice(0,base.length-extensionOf(base).length);
 return [base,...policy.resolution.extensions.map(extension=>base+extension),...rewrite===undefined?[]:[stem+rewrite],...policy.resolution.extensions.map(extension=>join(base,policy.resolution.index+extension))];
}

const resolveRelativeV1=(from:string,specifier:string,policy:LandImagePolicyV1):string|undefined=>landImageCandidatesV1(resolve(dirname(from),specifier),policy).find(candidate=>{try{return statSync(candidate).isFile();}catch{return false;}});

/** 🔍️ The files one captured module names: relative specifiers resolved by the policy's rule (exact, then an extension, then the rewrite of `.js` to `.ts`, then an index file) and package names resolved by the runtime, both only when they land below a root. */
function dependenciesV1(root:string,entry:Pick<EntryV1,"absolute"|"loader">,specifiers:readonly string[],policy:LandImagePolicyV1,ports:LandImagePortsV1):readonly string[]{
 if(entry.loader==="json")return [];
 const found=new Set<string>();
 for(const specifier of specifiers){
  if(specifier.startsWith("node:")||specifier.startsWith("bun:"))continue;
  const target=specifier.startsWith(".")?resolveRelativeV1(entry.absolute,specifier,policy):(ports.resolveBare??defaultBareV1)(specifier,entry.absolute);
  if(target===undefined)continue;
  const real=(()=>{try{return realpathSync(target);}catch{return target;}})(),path=insideRootsV1(root,real,policy);
  if(path!==undefined)found.add(path);
 }
 return [...found].sort(byBytes);
}

type PassV1=Readonly<{files:ReadonlyMap<string,EntryV1>;settled:boolean}>;

function passV1(root:string,starts:readonly string[],previous:ReadonlyMap<string,EntryV1>,policy:LandImagePolicyV1,ports:LandImagePortsV1):PassV1{
 const files=new Map<string,EntryV1>(),queue=[...starts];
 while(queue.length){
  const path=queue.pop()!;
  if(files.has(path))continue;
  const absolute=join(root,path),known=previous.get(path);
  let entry:EntryV1;
  if(known!==undefined&&(()=>{try{return stampOf(absolute)===known.stamp;}catch{return false;}})())entry=known;
  else{
   const {bytes,stamp}=readStableV1(absolute,policy.capture.readAttempts),text=bytes.toString("utf8"),loader=policy.loaders[extensionOf(path) as keyof typeof policy.loaders],sha256=hex(bytes);
   const specifiers=loader==="json"?[]:landSpecifiersV1(text,true);
   entry={path,absolute,stamp,bytes,sha256,text,loader,dependencies:dependenciesV1(root,{absolute,loader},specifiers,policy,ports),broken:(ports.syntax??defaultSyntaxV1)(text,loader)};
  }
  files.set(path,entry);
  if(files.size>policy.capture.maximumFiles)throw refuseBuildV1("invalid","land.tool-image-exceeds-files",{maximumFiles:String(policy.capture.maximumFiles)});
  for(const dependency of entry.dependencies)queue.push(dependency);
 }
 let settled=true;
 for(const entry of files.values())try{if(stampOf(entry.absolute)!==entry.stamp)settled=false;}catch{settled=false;}
 return {files,settled};
}

/** 📸️ Reads the closure of the entry modules below the roots until two passes agree (a pass re-reads only the files whose stamp moved), and describes it. Reads are stable per file (stamp before equals stamp after); a module that does not parse is listed, not hidden. Throws when the closure grows past the policy's bounds. */
export function landImageBuildV1(request:LandImageRequestV1):Readonly<{image:LandImageV1;entries:ReadonlyMap<string,EntryV1>}>{
 const policy=request.policy??policyFile,ports=request.ports??{},now=ports.now??Date.now,begin=now(),root=realpathSync(request.root);
 const starts=request.entries.map(entry=>{const path=insideRootsV1(root,realpathSync(entry),policy);if(path===undefined)throw refuseBuildV1("invalid","land.tool-image-entry-lies-outside-the-roots",{entry:String(entry)});return path;});
 let previous:ReadonlyMap<string,EntryV1>=new Map(),pass:PassV1,attempts=0;
 do{attempts++;pass=passV1(root,starts,previous,policy,ports);previous=pass.files;}while(!pass.settled&&attempts<policy.capture.attempts);
 const rows=[...pass.files.values()].map(entry=>({path:entry.path,sha256:entry.sha256,bytes:entry.bytes.length})),bytes=rows.reduce((sum,row)=>sum+row.bytes,0);
 if(bytes>policy.capture.maximumBytes)throw refuseBuildV1("invalid","land.tool-image-exceeds-bytes",{maximumBytes:String(policy.capture.maximumBytes)});
 const broken=[...pass.files.values()].filter(entry=>entry.broken!==undefined).map(entry=>({path:entry.path,message:entry.broken!}));
 return {image:{version:1,root,digest:landImageDigestV1(rows),files:rows.sort((left,right)=>byBytes(left.path,right.path)),bytes,settled:pass.settled,attempts,broken,milliseconds:now()-begin},entries:pass.files};
}

const stack:Map<string,ServedV1>[]=[];
let registered=false;
const unseenOf=new WeakMap<Map<string,ServedV1>,Set<string>>();
let layout:Readonly<{root:string;policy:LandImagePolicyV1;salt:string}>|undefined;

/** 🧂️ The line appended to every module the plugin serves: it names the realpath root the load happened below. Bun's runtime transpiler cache is keyed by the bytes of the source alone, while a plugin that resolves a specifier makes it print the resolved ABSOLUTE path into the output; two overlays holding identical bytes would otherwise share one entry whose imports point into whichever overlay wrote it first (and fail, or silently load that tree's code, once it is gone). With the line the key differs per root, and modules no plugin touches keep sharing their entries across roots. The line is a comment, so lines, columns and source maps are unchanged.
 * @see ./🧬️schema/🔣️.json transpileSalt */
export function landImageSaltV1(root:string,policy:LandImagePolicyV1=policyFile):string{
 const salt=policy.transpileSalt;
 return "\n"+salt.prefix+hex(posix(root).replace(/\/+$/u,"")).slice(0,salt.digestLength)+"\n";
}

const escaped=(text:string):string=>text.replace(/[.*+?^${}()|[\]\\]/gu,"\\$&");

/** 📤️ What a load of one path below a root is answered with: the captured bytes of the active image, or, for a module the image does not hold (or while no image is active), the live file read now. The runtime of the plugin accepts no "no answer" for a load, so a module that is not captured is passed through by reading it here, and it is listed as unseen. */
function serveV1(path:string):ServedV1{
 const table=stack[stack.length-1],served=table?.get(path);
 if(served!==undefined)return served;
 const policy=layout?.policy??policyFile,inside=layout===undefined?undefined:insideRootsV1(layout.root,path,layout.policy);
 if(table!==undefined&&inside!==undefined)unseenOf.get(table)?.add(inside);
 return {text:readFileSync(path,"utf8"),loader:policy.loaders[extensionOf(path) as keyof typeof policy.loaders]};
}

function resolveServedV1(specifier:string,importer:string|undefined):string|undefined{
 const table=stack[stack.length-1];
 if(table===undefined||layout===undefined)return undefined;
 if(!isAbsolute(specifier)&&importer===undefined)return undefined;
 const base=isAbsolute(specifier)?specifier:resolve(dirname(importer!),specifier);
 return landImageCandidatesV1(base,layout.policy).find(candidate=>table.has(candidate));
}

function registerV1(policy:LandImagePolicyV1):void{
 if(registered)return;
 registered=true;
 const filter=new RegExp("(?:^|[\\\\/])(?:"+policy.roots.map(escaped).join("|")+")[\\\\/].*\\.(?:"+Object.keys(policy.loaders).map(extension=>escaped(extension.slice(1))).join("|")+")$","u");
 Bun.plugin({name:"semio-land-image",setup(build){
  build.onResolve({filter:/^(?:\.{1,2}[\\/]|[\\/]|[A-Za-z]:[\\/])/u},args=>{
   const path=resolveServedV1(args.path,args.importer);
   return path===undefined?undefined:{path};
  });
  build.onLoad({filter},args=>{
   const served=serveV1(args.path);
   if(served.loader!=="json")return {contents:layout!==undefined&&layout.policy.transpileSalt.loaders.includes(served.loader)?served.text+layout.salt:served.text,loader:served.loader as "ts"|"tsx"|"js"};
   const value=served.value??=JSON.parse(served.text);
   return {exports:{default:value,...value!==null&&typeof value==="object"&&!Array.isArray(value)?value:{}},loader:"object"};
  });
 }});
}

/** 🔒️ Captures the closure of the entries (waiting, bounded, while a module does not parse because a peer is in the middle of an edit), serves every later load of a captured path from the captured bytes for as long as the handle lives, and says in both languages what it holds. A module that no entry reaches is loaded from the live tree as before and listed by `unseen()`. Nothing is written to disk. */
export async function landImageInstallV1(request:LandImageRequestV1):Promise<LandImageHandleV1>{
 const policy=request.policy??policyFile,ports=request.ports??{},notice=ports.notice??(()=>{}),sleep=ports.sleep??(milliseconds=>new Promise<void>(accept=>{setTimeout(accept,milliseconds);})),now=ports.now??Date.now,limit=now()+policy.capture.brokenWaitMilliseconds;
 let built=landImageBuildV1(request),announced=false;
 while(built.image.broken.length&&now()<limit){
  const first=built.image.broken[0]!;
  if(!announced){announced=true;notice(landImageTextV1(policy,"broken",{count:built.image.broken.length,path:first.path,message:first.message,seconds:Math.round(policy.capture.brokenWaitMilliseconds/1000)}));}
  await sleep(policy.capture.brokenPollMilliseconds);
  built=landImageBuildV1(request);
 }
 const {image,entries}=built,digest=image.digest.slice(0,12);
 if(image.broken.length){const first=image.broken[0]!;notice(landImageTextV1(policy,"still-broken",{count:image.broken.length,path:first.path,message:first.message,seconds:Math.round(policy.capture.brokenWaitMilliseconds/1000)}));}
 if(!image.settled)notice(landImageTextV1(policy,"unsettled",{digest,attempts:image.attempts}));
 notice(landImageTextV1(policy,"captured",{digest,files:image.files.length,mebibytes:(image.bytes/1048576).toFixed(1),seconds:(image.milliseconds/1000).toFixed(1)}));
 const table=new Map<string,ServedV1>();
 for(const entry of entries.values()){
  if(entry.broken!==undefined)continue;
  table.set(entry.absolute,{text:entry.text,loader:entry.loader});
 }
 const missed=new Set<string>();
 unseenOf.set(table,missed);
 registerV1(policy);
 layout={root:image.root,policy,salt:landImageSaltV1(image.root,policy)};
 stack.push(table);
 return {image,unseen:()=>[...missed].sort(byBytes),dispose:()=>{const at=stack.indexOf(table);if(at>=0)stack.splice(at,1);}};
}

/** 🏷️ The workspace the tool of this module lives in: the nearest ancestor of `file` that holds the first root of the policy. */
export function landImageToolRootV1(file:string,policy:LandImagePolicyV1=policyFile):string{
 for(let directory=dirname(file);;directory=dirname(directory)){
  if(existsSync(join(directory,policy.roots[0]!)))return directory;
  if(dirname(directory)===directory)throw refuseBuildV1("invalid","land.tool-root-not-found-for",{file:String(file)});
 }
}

/** 🚉️ Runs one landing from one image of its own tool: the modules `entry` reaches are captured when the landing starts and every later lazy import of the landing, its gates, the test-file runner and the type check among them, comes from that capture; a peer's later edit or half edit applies to the next landing only. Short commands (`checkout`, `delete`, `status`) and `change`, which lands nothing, run from the live tree. The stage under judgement is data (the overlay), never part of the image: a stage that changes the tool is judged by the tool that will land it.
 * @see ../⌨️command/🟦️.ts the command that runs */
export async function runLandImagedV1(entry:string,root:string,args:readonly string[],environment:NodeJS.ProcessEnv,rest:CommandRestV1=[] as unknown as CommandRestV1,ports:LandImagePortsV1={}):Promise<number>{
 const policy=policyFile,words=args.filter(word=>!word.startsWith("-")),shortRun=policy.short.includes(words[0]??"");
 const load=async():Promise<typeof landCommandV1>=>(await import(entry)).runLandCliV1;
 if(shortRun)return (await load())(root,args,environment,...rest);
 const notice=ports.notice??(line=>{process.stderr.write(line+"\n");});
 const handle=await landImageInstallV1({root:landImageToolRootV1(entry,policy),entries:[entry],ports:{...ports,notice}});
 try{
  notice(landImageTextV1(policy,"importing"));const command=await load();notice(landImageTextV1(policy,"invoking"));
  const code=await command(root,args,environment,...rest);
  const missed=handle.unseen();
  if(missed.length)process.stderr.write(landImageTextV1(policy,"unseen",{count:missed.length,path:missed[0]!})+"\n");
  return code;
 }finally{handle.dispose();}
}

/** ▶️ `repo land` as the front door calls it: the land command of this tree, run from one image. */
export const runLandCliV1:typeof landCommandV1=(root,args,environment,...rest)=>runLandImagedV1(fileURLToPath(new URL("../⌨️command/🟦️.ts",import.meta.url)),root,args,environment,rest);

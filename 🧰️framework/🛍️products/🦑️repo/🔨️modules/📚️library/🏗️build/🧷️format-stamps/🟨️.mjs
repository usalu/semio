import {noticeLanguagesV1} from "../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import schemaContract from"./🧬️schema/🔣️.json"with{type:"json"};
import dependencyAdmission from"../📥️source/🔏️closure/🔁️dependencies/🧬️schema/🔣️.json"with{type:"json"};
import{createHash}from"node:crypto";
import{closeSync,constants,existsSync,fstatSync,lstatSync,openSync,readlinkSync,readSync,renameSync,symlinkSync,unlinkSync,writeSync}from"node:fs";
import{dirname,isAbsolute,join,resolve}from"node:path";
import{fileURLToPath}from"node:url";
import{abortLeaseRootV1,registerLeaseImplementationProviderV1,registerLeaseYieldHandlerV1}from"../../../../../../🔨️modules/🏃️process/🔒️leases/📈️standing/🟦️.ts";
import{implementationPinnedV1,physicalSourceOriginV1}from"../📥️inputs/🔏️revision/🟨️.mjs";
import{laneBoundPathV1}from"../📸️snapshot/🧲️lane-bound/🟨️.mjs";
import{STALE_IMPLEMENTATION_CODE_V1,STALE_IMPLEMENTATION_CODES_V1,churnReasonTextV1,churnTextV1,concurrentEditDiagnosticV1,concurrentEditOfV1,restartExpectedV1,installRestartableFailureHandlerV1}from"../../../../../../🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
const protocol=JSON.parse(JSON.stringify(schemaContract.$defs.Protocol.const));
const staleCode=STALE_IMPLEMENTATION_CODE_V1,tableCode="SEMIO_STAMP_TABLE_INVALID";
/** 📖️ The closed protocol of the stamp table exactly as the schema declares it. */
export function formatStampProtocolV1(){return JSON.parse(JSON.stringify(protocol));}
/** 🌐️ The languages a message is rendered in: the one the language protocol chooses, both declared languages when it chooses none. */
export function formatStampLanguagesV1(environment=process.env){
 return [...noticeLanguagesV1(protocol.languages,environment)];
}
/** 💬️ Renders one declared message in one language; every placeholder must be given. */
export function formatStampTextV1(language,key,values={}){
 const table=protocol.texts[language];if(!table||typeof table[key]!=="string")throw Error("Declared stamp text required: "+language+"."+key);
 return table[key].replace(/\{([a-z]+)\}/gu,(_,name)=>{if(!Object.hasOwn(values,name))throw Error("Stamp text placeholder required: "+name);return String(values[name]);});
}
/** 📣️ The localized report of moved stamps: one line per moved stamp (bounded), then what the process does with the resource. */
export function renderStaleImplementationV1(languages,moved,context="",kind="yield"){
 const shown=moved.slice(0,protocol.maximumReportedStamps),hidden=moved.length-shown.length;
 return languages.map(language=>[...shown.map(row=>formatStampTextV1(language,"moved",row)),...(hidden>0?[formatStampTextV1(language,"more",{count:hidden})]:[]),formatStampTextV1(language,kind,{resource:context||"-"})].join(" ")).join("\n");
}
/** 🚧️ Raised when the declared stamps on disk differ from the stamps of the loaded implementation: the holder must yield without producing. */
export class StaleImplementationErrorV1 extends Error{
 constructor(moved,{context="",kind="yield",languages=protocol.languages}={}){
  super(renderStaleImplementationV1(languages,moved,context,kind));
  this.name="StaleImplementationErrorV1";this.code=staleCode;this.moved=Object.freeze(moved.map(row=>Object.freeze({...row})));this.context=context;this.kind=kind;
 }
}
const sorted=value=>Array.isArray(value)?value.map(sorted):value!==null&&typeof value==="object"?Object.fromEntries(Object.keys(value).sort().map(key=>[key,sorted(value[key])])):value;
const canonical=value=>JSON.stringify(sorted(value));
const isMap=value=>value!==null&&typeof value==="object"&&!Array.isArray(value);
const scalar=value=>typeof value==="string"?value:canonical(value);
function differences(id,own,live){
 if(isMap(own)&&isMap(live)){
  const keys=[...new Set([...Object.keys(own),...Object.keys(live)])].sort();
  return keys.filter(key=>canonical(own[key])!==canonical(live[key])).map(key=>({id:id+"."+key,own:own[key]===undefined?"-":scalar(own[key]),live:live[key]===undefined?"-":scalar(live[key])}));
 }
 return canonical(own)===canonical(live)?[]:[{id,own:scalar(own),live:scalar(live)}];
}
const invalid=(languages,key,values)=>Object.assign(Error(languages.map(language=>formatStampTextV1(language,key,values)).join("\n")),{code:tableCode});
function extract(entry,document,languages,path){
 let value=document;
 for(const part of entry.pointer.split("/").slice(1).map(part=>part.replace(/~1/gu,"/").replace(/~0/gu,"~"))){
  if(value===null||typeof value!=="object"||!Object.hasOwn(value,part))throw invalid(languages,"missing",{id:entry.id,pointer:entry.pointer,path});
  value=value[part];
 }
 if(entry.member===undefined)return value;
 if(!isMap(value))throw invalid(languages,"missing",{id:entry.id,pointer:entry.pointer,path});
 return Object.fromEntries(Object.entries(value).map(([key,row])=>[key,row?.[entry.member]]));
}
const pause=milliseconds=>{Atomics.wait(new Int32Array(new SharedArrayBuffer(4)),0,0,milliseconds);};
function liveJsonReader(limits){
 const cache=new Map();
 const read=path=>{
  const descriptor=openSync(path,constants.O_RDONLY);
  try{
   const row=fstatSync(descriptor,{bigint:true}),key=[row.dev,row.ino,row.size,row.mtimeNs,row.ctimeNs].join(":"),cached=cache.get(path),settled=Date.now()-Number(row.mtimeNs/1000000n)>limits.settleMilliseconds;
   if(cached?.key===key)return cached.document;
   if(row.size>BigInt(limits.maximumSchemaBytes))throw Error("Bounded stamp schema required");
   const bytes=Buffer.alloc(Number(row.size));let offset=0;
   while(offset<bytes.length){const count=readSync(descriptor,bytes,offset,bytes.length-offset,offset);if(!count)break;offset+=count;}
   if(offset!==bytes.length)throw Error("Stamp schema shortened during read");
   const document=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(bytes));if(settled)cache.set(path,{key,document});else cache.delete(path);return document;
  }finally{closeSync(descriptor);}
 };
 return path=>{for(let attempt=1;;attempt++){try{return read(path);}catch(error){if(attempt>=limits.readAttempts)throw error;pause(limits.readRetryMilliseconds);}}};
}
/** 🔖️ Creates one stamp registry over a workspace library root: processes declare the stamps they loaded, the registry compares them with the table declared on disk now. */
export function createFormatStampsV1({base,table=protocol,environment=process.env,read}={}){
 if(typeof base!=="string"||!base)throw Error("Library root of the stamp table required");
 const root=laneBoundPathV1(base,environment),entries=new Map(table.stamps.map(entry=>[entry.id,entry])),owned=new Map(),reader=read??liveJsonReader(table);
 const entryOf=id=>{const entry=entries.get(id);if(!entry)throw invalid(formatStampLanguagesV1(environment),"unknown",{id});return entry;};
 const live=id=>{
  const entry=entryOf(id),path=join(root,...entry.schema.split("/"));let document;
  try{document=reader(path);}catch(error){throw invalid(formatStampLanguagesV1(environment),"unreadable",{path,reason:String(error?.message??error)});}
  return extract(entry,document,formatStampLanguagesV1(environment),path);
 };
 const moved=ids=>[...ids].filter(id=>owned.has(id)).flatMap(id=>differences(id,owned.get(id),live(id)));
 const ensureCurrent=(ids=[...owned.keys()],context="",kind="yield")=>{if(implementationPinnedV1())return;const rows=moved(ids);if(rows.length)throw new StaleImplementationErrorV1(rows,{context,kind,languages:formatStampLanguagesV1(environment)});};
 const idsOf=resource=>[...new Set(table.resources.filter(row=>resource.startsWith(row.prefix)).flatMap(row=>row.stamps))].filter(id=>owned.has(id));
 const guard=admission=>{if(admission.mode!=="exclusive"||typeof admission.resource!=="string")return;const ids=idsOf(admission.resource);if(ids.length)ensureCurrent(ids,admission.resource,"yield");};
 return Object.freeze({declare(id,document){owned.set(id,extract(entryOf(id),document,formatStampLanguagesV1(environment),"declared document"));},owned:()=>new Map(owned),live,moved,ensureCurrent,idsOf,guard});
}
/** 🛡️ Registers a registry as an admission guard of the lease layer: it runs for every granted exclusive lease and every wait round of a queued exclusive request. */
export function registerFormatStampGuardV1(registry,target=globalThis){
 const key=Symbol.for(protocol.admissionGuardRegistry),guards=target[key]??=new Set();guards.add(registry.guard);
 return()=>guards.delete(registry.guard);
}
/** 🧱️ Whether an error is the load failure of a module another process was editing: a file that no longer parses, resolves or exports what its importer names. The next process loads the finished edit. A failure aggregated by a bundler (`Bun.build`) is a product Source problem, never this class. */
export function isHalfEditedModuleLoadV1(error){
 if(error===null||typeof error!=="object")return false;
 const policy=protocol.loadFailure;
 return policy.names.includes(error.name)||error.name==="SyntaxError"&&String(error.message).startsWith(policy.syntaxErrorPrefix);
}
const missingPackage=/Cannot find (?:package|module) '([^']+)'/u,importerOf=/(?:imported )?from '?([^'\s]+)'?/u;
const moduleOfLoadV1=value=>{const named=typeof value.position?.file==="string"?value.position.file:typeof value.referrer==="string"?value.referrer:importerOf.exec(String(value.message))?.[1];return typeof named==="string"&&isAbsolute(named)?named:undefined;};
const entryOf=(lstat,path)=>{try{return lstat(path);}catch{return undefined;}};
/** 🏚️ Tells whether a module-resolution failure is the footprint of a dependency store that is not attached: the missing bare package resolves through a `node_modules` (or a package link inside it) found above the importing file that is a link whose target does not exist, as after the storage image behind it was detached. Returns the package, the dangling link and its target, `undefined` for any other failure (a relative specifier, a missing package behind a healthy link). The file system access is injectable so the rule runs on a fake tree.
 * @see ./🧪️tests/🏚️dangling-store/🟦️.ts */
export function danglingDependencyStoreOfV1(error,{lstat=lstatSync,exists=existsSync,readlink=readlinkSync,cwd=()=>process.cwd()}={}){
 const seen=new Set(),walk=(value,depth)=>{
  if(value===null||typeof value!=="object"||seen.has(value)||depth>8)return undefined;seen.add(value);
  if(value.code===protocol.danglingStore.code)return{package:value.package,link:value.link,target:value.target};
  const text=String(value.message??""),named=missingPackage.exec(text)?.[1];
  if(named!==undefined&&!/^(?:\.|\/|[A-Za-z]:|node:|bun:)/u.test(named)){
   const parts=named.split("/"),name=named.startsWith("@")?parts.slice(0,2).join("/"):parts[0],importer=importerOf.exec(text)?.[1]??value.position?.file;
   const target=link=>resolve(dirname(link),readlink(link));
   for(let directory=typeof importer==="string"?dirname(importer):cwd();;directory=dirname(directory)){
    for(const link of[join(directory,"node_modules"),join(directory,"node_modules",name)])if(entryOf(lstat,link)?.isSymbolicLink()&&!exists(link))return{package:name,link,target:target(link)};
    if(dirname(directory)===directory)break;
   }
  }
  for(const inner of[value.cause,...(Array.isArray(value.errors)?value.errors:[])]){const found=walk(inner,depth+1);if(found)return found;}
  return undefined;
 };
 return walk(error,0);
}
/** 🏚️ A command that cannot start because the store behind its `node_modules` is not attached: bilingual, naming the package, the dangling link and the store path it points to, failing fast with its own exit code instead of asking for a restart. */
export class DanglingDependencyStoreErrorV1 extends Error{
 constructor(facts,languages,cause){
  super(languages.map(language=>formatStampTextV1(language,"danglingstore",facts)).join("\n"),{cause});
  this.name="DanglingDependencyStoreErrorV1";this.code=protocol.danglingStore.code;this.package=facts.package;this.link=facts.link;this.target=facts.target;
 }
}
const generationOf=(target,rule)=>{const parts=resolve(target).split(/[\\/]+/u),index=parts.lastIndexOf(rule.generationDirectory);return index>0&&parts.length-index-1>=rule.minimumDepth;};
/** 🩹️ Heals a dangling dependency store link without a person: removes exactly the link `facts` names when it is a symbolic link whose target is a path below a generation directory of a dependency store (`j/<id>/...`) that stays missing for the declared settle time, so the dependency stage publishes it again from the attached store; it never touches a store, a target or any other link. The link is first renamed aside (atomic), re-read there and only then removed: a link a peer published in the meantime is put back when its place is still free (the peer's newer link wins otherwise), so a concurrent publisher is never overridden. `foreign` = not a link into store generations (left untouched), `healthy` = the target exists again or the link changed, `failed` = the file system refused.
 * @see ./🧪️tests/🩹️heal/🟦️.ts */
export function healDanglingDependencyStoreV1(facts,{languages=formatStampLanguagesV1(),lstat=lstatSync,exists=existsSync,readlink=readlinkSync,rename=renameSync,unlink=unlinkSync,symlink=symlinkSync,sleepSync=pause,token=()=>process.pid+"-"+Date.now().toString(36)}={}){
 const rule=protocol.danglingStore.heal,done=(status,key)=>({status,message:key?languages.map(language=>formatStampTextV1(language,key,facts)).join("\n"):""});
 const verdict=()=>{
  const entry=entryOf(lstat,facts.link);
  if(!entry?.isSymbolicLink())return undefined;
  let raw;try{raw=readlink(facts.link);}catch{return undefined;}
  const target=resolve(dirname(facts.link),raw);
  if(target!==resolve(facts.target))return undefined;
  return exists(facts.link)?undefined:raw;
 };
 if(!isAbsolute(facts.link)||!generationOf(facts.target,rule))return done("foreign");
 const raw=verdict();if(raw===undefined)return done("healthy");
 sleepSync(rule.settleMilliseconds);
 if(verdict()!==raw)return done("healthy");
 const aside=facts.link+rule.quarantineInfix+token();
 try{
  rename(facts.link,aside);
  const entry=entryOf(lstat,aside);let held;try{held=entry?.isSymbolicLink()?readlink(aside):undefined;}catch{}
  if(held!==raw||exists(aside)){try{symlink(held??raw,facts.link,"junction");}catch{}try{unlink(aside);}catch{}return done("healthy");}
  unlink(aside);
  return done("removed","danglingheal");
 }catch{try{if(entryOf(lstat,aside)&&!entryOf(lstat,facts.link))rename(aside,facts.link);}catch{}return done("failed");}
}
/** 🔎️ Finds a stale-implementation, half-edited-module or escaped concurrent-edit failure in an error, its causes and aggregated errors, also when only the exit code of a captured child crossed the process boundary. */
export function staleImplementationOfV1(error,environment=process.env){
 const readmission=dependencyAdmission.$defs.Readmission.const.exitCode;
 const dependencyExit=value=>value?.name==="OwnedCommandFailure"&&value.label==="repository:command"&&value.outcome?.status===readmission&&value.outcome.signal===null;
 const seen=new Set(),walk=(value,depth,bundled=false)=>{
  if(value===null||typeof value!=="object"||seen.has(value)||depth>8)return undefined;seen.add(value);
  if(value.replicaUnsettled===true)return{origin:"error",moved:[],message:protocol.loadFailure.unsettledPrefix+String(value.message).split("\n")[0].slice(0,300)};
  if(protocol.loadFailure.ownerCodes.includes(value.code))return undefined;
  if(dependencyExit(value)||STALE_IMPLEMENTATION_CODES_V1.has(value.code)&&dependencyExit(value.cause)){
   const message=STALE_IMPLEMENTATION_CODES_V1.has(value.code)?String(value.message):formatStampLanguagesV1(environment).map(language=>dependencyAdmission.$defs.Protocol.const.texts[language].handoff.replace("{code}",String(readmission))).join("\n");
   return{origin:"error",moved:[],message,dependencyReadmission:true};
  }
  if(STALE_IMPLEMENTATION_CODES_V1.has(value.code))return{origin:"error",moved:value.moved??[],message:String(value.message)};
  if(!bundled&&isHalfEditedModuleLoadV1(value)&&!danglingDependencyStoreOfV1(value)){const module=moduleOfLoadV1(value);return{origin:"load",moved:[],message:String(value.message).split("\n")[0].slice(0,300)+(typeof value.position?.file==="string"?" ("+value.position.file+(Number.isInteger(value.position.line)?":"+value.position.line:"")+")":""),...module===undefined?{}:{path:module}};}
  if(value.name==="OwnedCommandFailure"&&value.outcome?.status===protocol.exitCode)return{origin:"exit",moved:[],message:""};
  for(const inner of[value.cause,...(Array.isArray(value.errors)?value.errors:[])]){const found=walk(inner,depth+1,bundled||Array.isArray(value.errors));if(found)return found;}
  return undefined;
 };
 const found=walk(error,0);if(found)return found;
 const edit=concurrentEditOfV1(error);if(edit===undefined)return undefined;
 return{origin:"edit",moved:[],message:String(error?.message??error).split("\n")[0].slice(0,300),edit,diagnostic:concurrentEditDiagnosticV1(error)};
}
/** 💬️ The announcement of a restart after a concurrent edit escaped every layer of the process, one text per selected language, each with the wording of the reason in that language. */
export function renderEditRestartV1(languages,edit,values,diagnostic){return languages.map(language=>formatStampTextV1(language,"editfailure",{path:edit.path,reason:churnReasonTextV1(language,edit.reason),...values})+(diagnostic?"\n"+churnTextV1(language,"detail",diagnostic):"")).join("\n");}
/** 🚪️ Ends a captured command process with the declared exit code when its failure is a stale implementation, a half-edited module or a concurrent edit that escaped every layer (that one first waits the declared pause, so the restart finds the edit settled); any other failure is left to the caller. */
export function exitIfStaleImplementationV1(error,{write=text=>{try{writeSync(2,text);}catch{}},exit=code=>process.exit(code),sleepSync=pause,environment=process.env}={}){
 const stale=staleImplementationOfV1(error);
 if(!stale){const dangling=danglingDependencyStoreOfV1(error);if(dangling){const healed=healDanglingDependencyStoreV1(dangling,{languages:formatStampLanguagesV1(environment),sleepSync});if(healed.status==="removed"){write(healed.message+"\n");exit(protocol.exitCode);return;}write(new DanglingDependencyStoreErrorV1(dangling,formatStampLanguagesV1(environment)).message+"\n");exit(protocol.danglingStore.exitCode);}return;}
 if(stale.origin==="edit"){
  const attempt=Number.parseInt(environment[protocol.reexecutionEnvironment]??"0",10)||0;
  if(attempt>=protocol.maximumReexecutions){if(stale.message)write(stale.message+"\n");}
  else{const delays=protocol.editFailure.backoffMs,delay=delays[Math.min(attempt,delays.length-1)];write(renderEditRestartV1(formatStampLanguagesV1(environment),stale.edit,{delay,attempt:attempt+1,maximum:protocol.maximumReexecutions},stale.diagnostic)+"\n");sleepSync(delay);}
 }
 else if(stale.origin!=="exit")write(stale.message+"\n");
 exit(protocol.exitCode);
}
installRestartableFailureHandlerV1(error=>{if(!restartExpectedV1())exitIfStaleImplementationV1(error);});
const origin=physicalSourceOriginV1(import.meta.url,import.meta.semioPhysicalSourceURL);
/** 🏷️ The registry of this process, rooted at the live library tree; it guards the exclusive resources it has declared stamps for. */
export const formatStampsV1=createFormatStampsV1({base:fileURLToPath(new URL("../../",origin))});
registerFormatStampGuardV1(formatStampsV1);
/** 🖊️ Declares the stamp of the implementation this process loaded from its own imported schema document. */
export function declareFormatStampV1(id,document){formatStampsV1.declare(id,document);}
/** ✅️ Throws a stale-implementation error when any of the declared stamps moved since this process loaded them. */
export function requireCurrentFormatStampsV1(ids,context,kind){formatStampsV1.ensureCurrent(ids,context,kind);}
registerLeaseImplementationProviderV1({components:()=>Object.fromEntries([...formatStampsV1.owned()].map(([id,value])=>[id,createHash("sha256").update(canonical(value)).digest("hex").slice(0,12)])),bound:resource=>formatStampsV1.idsOf(resource),moved:resource=>formatStampsV1.idsOf(resource).filter(id=>formatStampsV1.moved([id]).length>0)});
/** 🤝️ A holder asked to give a resource up ends the way an outdated implementation ends, whatever the reason: the outermost command starts again (exit 75) with the current code, and a stuck holder (no output and an idle process tree for the declared time) is restarted the same way instead of failing for the person who ran it; the request's message names why. */
registerLeaseYieldHandlerV1(request=>{
 const error=new StaleImplementationErrorV1([],{context:request.resource,kind:"yield"});error.message=request.message;if(!abortLeaseRootV1(error))exitIfStaleImplementationV1(error);
});

import {spawnSync} from "node:child_process";
import {existsSync,readFileSync,readdirSync} from "node:fs";
import {dirname,isAbsolute,join,relative,resolve,sep} from "node:path";
import {pathToFileURL} from "node:url";
import {runtimeParseTomlV1} from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/📄️parse/🟦️.ts";
import {GlobV1} from "../../../../../../../🔨️modules/⚙️runtime/🌐️glob/🟦️.ts";
import {manifestClosureMemoV1,manifestClosureV1} from "../../../⚡️caching/🦀️cargo/🧮️manifest-closure/🟦️.ts";
import {CLOSED_WORKSPACE_POLICY_V1 as policy,ClosedWorkspaceRefusalV1,closedWorkspaceV1,materializeClosedWorkspaceV1,workspaceDirectoryV1,type ClosedWorkspaceV1} from "../🟦️.ts";

type Table=Record<string,any>;
const slash=(path:string)=>path.split(sep).join("/");
const fill=(text:{en:string;de:string},values:Record<string,string|number>)=>[text.en,text.de].map(row=>row.replace(/\{(\w+)\}/gu,(_all,name:string)=>String(values[name]))).join(" / ");
/** 🧾️ What one closed invocation ran: the digest of the generated workspace, its closure and members, the exact argument vector and the exit status, issued from the very call that ran it. */
export type ClosedReceiptV1=Readonly<{digest:string;workspace:string;crates:readonly string[];members:readonly string[];argv:readonly string[];status:number|null}>;
/** 🪃️ Rewrites the generated workspace root back to the checkout root in streamed text, holding back only a tail that could still become the generated root. */
export type RebaserV1=Readonly<{push(text:string):string;flush():string}>;
/** 🛑️ The invocation stays on the whole workspace, with the reason in both languages. */
export type FullInvocationV1=Readonly<{kind:"full";reason:string;notice:string;silent:boolean}>;
/** 🔗️ The invocation runs against the generated closed workspace: the new argument vector, the workspace, the generated root, a notice, a rebaser for every text Cargo prints and the receipt. */
export type ClosedInvocationV1=Readonly<{kind:"closed";args:readonly string[];workspace:ClosedWorkspaceV1;generated:string;notice:string;rebaser:()=>RebaserV1;receipt:(status:number|null)=>ClosedReceiptV1}>;
/** 📥️ One invocation to close: the checkout root, the directory Cargo runs in, its arguments and the environment it runs with (`process.env` when absent: the lock settling asks the same Cargo, with the same configuration and toolchain, offline unless `online` is set: a preparation that is about to fetch the closure may settle it with the network), the directory for the generated workspaces and a cancellation. */
export type CloseInputV1=Readonly<{root:string;cwd:string;args:readonly string[];environment?:Readonly<Record<string,string|undefined>>;directory?:string;online?:boolean;signal?:AbortSignal}>;

/** 🪶️ Resets compiler wrappers for Cargo dependency preparation and lock metadata queries. */
export const cargoPreparationCompilerlessEnvironmentV1:Readonly<Record<string,string>>=Object.freeze({
 RUSTC_WRAPPER:"",RUSTC_WORKSPACE_WRAPPER:"",CARGO_BUILD_RUSTC_WRAPPER:"",CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER:"",
});

const reasons=policy.texts.reasons as Record<string,{en:string;de:string}>;
function settleLockV1(input:CloseInputV1):(manifest:string)=>void{
 const environment=input.environment??process.env;
 const probe={...environment,...cargoPreparationCompilerlessEnvironmentV1,RUSTC:environment.RUSTC??environment.CARGO_BUILD_RUSTC??"rustc"};
 return manifest=>{
  const run=spawnSync("cargo",["metadata","--format-version=1",...input.online===true?[]:["--offline"],"--manifest-path",manifest],{cwd:input.cwd,env:probe,stdio:["ignore","ignore","pipe"],encoding:"utf8",timeout:policy.settleSeconds*1000,...input.signal===undefined?{}:{signal:input.signal}});
  if(run.error!==undefined&&(run.error as Error).name==="AbortError")throw run.error;
  if(run.status!==0)throw new ClosedWorkspaceRefusalV1("lock",String(run.stderr??run.error??"").trim().split("\n")[0]!.slice(0,200));
 };
}

const full=(reason:string,detail=""):FullInvocationV1=>Object.freeze({kind:"full",reason,silent:(policy.silent as readonly string[]).includes(reason),notice:(["en","de"] as const).map(language=>policy.texts.full[language].replace("{reason}",(reasons[reason]?.[language]??reason)+(detail===""?"":" ("+detail+")"))).join(" / ")});

/** 🔬️ Reads the selection a Cargo argument vector makes: the subcommand, the manifest argument with its index, the package names, whether it selects the whole workspace and whether it is locked; `undefined` when the subcommand does not select crates. */
export function selectionOfV1(args:readonly string[]):Readonly<{manifest?:string;at?:number;names:readonly string[];whole:boolean;locked:boolean}>|undefined{
 if(!(policy.commands as readonly string[]).includes(args[0]??""))return undefined;
 const names:string[]=[];let manifest:string|undefined,at:number|undefined,whole=false,locked=false;
 for(let index=1;index<args.length;index++){
  const argument=args[index]!;
  if(argument==="--")break;
  if((policy.lockFlags as readonly string[]).includes(argument))locked=true;
  else if((policy.wholeWorkspaceFlags as readonly string[]).some(flag=>argument===flag||argument.startsWith(flag+"=")))whole=true;
  else if(argument==="--manifest-path"){manifest=args[index+1];at=index+1;index++;}
  else if(argument.startsWith("--manifest-path=")){manifest=argument.slice(16);at=index;}
  else if(argument==="-p"||argument==="--package"){const name=args[++index];if(name!==undefined)names.push(name);}
  else if(argument.startsWith("--package="))names.push(argument.slice(10));
  else if(/^-p[^-]/u.test(argument))names.push(argument.slice(2));
 }
 return {...manifest===undefined?{}:{manifest,at:at!},names,whole,locked};
}

function expandMembers(at:string,patterns:readonly string[]):string[]{
 const found:string[]=[];
 for(const pattern of patterns){
  let current=[at];
  for(const segment of pattern.split("/").filter(part=>part&&part!==".")){
   const next:string[]=[];
   for(const directory of current){
    if(/[*?]/u.test(segment)){const expression=new RegExp("^"+segment.replace(/[.+^${}()|\\[\]]/gu,"\\$&").replace(/\*/gu,"[^/]*").replace(/\?/gu,"[^/]")+"$","u");let names:string[]=[];try{names=readdirSync(directory);}catch{}for(const name of names)if(expression.test(name))next.push(join(directory,name));}
    else next.push(join(directory,segment));
   }
   current=next;
  }
  found.push(...current);
 }
 return found;
}

/** 🔎️ The directories of the named packages among the members of the workspace at `workspace`, read member by member and tolerant of every member that is missing or unreadable (the very members a closed workspace is for); stops when all names are found, `undefined` when one is not.
 * @see https://doc.rust-lang.org/cargo/reference/workspaces.html */
export function packageDirectoriesV1(root:string,workspace:string,names:readonly string[]):readonly string[]|undefined{
 let table:Table;try{table=runtimeParseTomlV1(readFileSync(join(workspace,policy.manifest),"utf8")) as Table;}catch{return undefined;}
 const pending=new Set(names),found=new Map<string,string>(),excluded=(table.workspace?.exclude??[]).map((value:string)=>new GlobV1(value)),own=(name:unknown)=>typeof name==="string"&&pending.has(name);
 const candidates=[...(table.package!==undefined?[workspace]:[]),...expandMembers(workspace,Array.isArray(table.workspace?.members)?table.workspace.members.filter((value:unknown):value is string=>typeof value==="string"):[])];
 for(const directory of candidates){
  if(pending.size===0)break;
  const local=slash(relative(workspace,directory));if(local!==""&&excluded.some((pattern:{match:(path:string)=>boolean})=>pattern.match(local)))continue;
  try{const name=(runtimeParseTomlV1(readFileSync(join(directory,policy.manifest),"utf8")) as Table).package?.name;if(own(name)){found.set(name,slash(relative(root,directory))||".");pending.delete(name);}}catch{}
 }
 return pending.size===0?names.map(name=>found.get(name)!):undefined;
}

/** 🌊️ A rebaser that turns every occurrence of `from` into `to` in streamed text, in the three spellings Cargo prints a path in: as it is, with backslashes escaped (JSON on Windows) and as the percent-encoded path of a `file://` URL (a package id of Cargo's JSON messages, an emoji directory included); only a tail that could still become one of them is held back until the next chunk.
 * @see https://doc.rust-lang.org/cargo/reference/external-tools.html */
export function rebaserV1(from:string,to:string):RebaserV1{
 const forms:[string,string][]=[[from,to]],add=(source:string,target:string)=>{if(source!==""&&!forms.some(row=>row[0]===source))forms.push([source,target]);};
 if(from.includes("\\"))add(from.replaceAll("\\","\\\\"),to.replaceAll("\\","\\\\"));
 try{add(pathToFileURL(from).pathname,pathToFileURL(to).pathname);}catch{}
 let held="";
 const rewrite=(text:string,final:boolean):string=>{
  let result="",index=0;
  for(;;){
   let at=-1,form:[string,string]|undefined;
   for(const row of forms){const found=text.indexOf(row[0],index);if(found>=0&&(at<0||found<at||found===at&&row[0].length>form![0].length)){at=found;form=row;}}
   if(form===undefined)break;
   result+=text.slice(index,at)+form[1];index=at+form[0].length;
  }
  const rest=text.slice(index);let keep=0;
  if(!final)for(const [source] of forms)for(let length=Math.min(source.length-1,rest.length);length>keep;length--)if(source.startsWith(rest.slice(rest.length-length))){keep=length;break;}
  held=rest.slice(rest.length-keep);return result+rest.slice(0,rest.length-keep);
 };
 return {push:text=>{const joined=held+text;held="";return rewrite(joined,false);},flush:()=>{const joined=held;held="";return rewrite(joined,true);}};
}

/** 🔒️ Closes one Cargo invocation: the packages it selects (`-p`, or the package of its manifest) give the roots, the path-dependency closure of every kind of dependency of those roots gives the crates, the generated workspace of that closure replaces the manifest argument, and the lock is held (`--locked` is added when neither `--locked` nor `--frozen` is given, so a lock that needs an update is refused as it is in the whole workspace). A command that selects no crates, the whole workspace, a virtual or patched manifest, a path above the limit or a closure that cannot be derived stays on the whole workspace and says why.
 * @see ../🧬️schema/🔣️.json
 * @see ../🧪️tests/🟦️.ts */
export function closeCargoInvocationV1(input:CloseInputV1):FullInvocationV1|ClosedInvocationV1{
 const root=resolve(input.root),selection=selectionOfV1(input.args);
 if(selection===undefined)return full("command");
 if(selection.whole)return full("workspace");
 const manifest=resolve(input.cwd,selection.manifest??policy.manifest),local=relative(root,manifest);
 if(local===""||local===".."||local.startsWith(".."+sep)||isAbsolute(local)||!existsSync(manifest))return full("manifest");
 input.signal?.throwIfAborted();
 const workspace=workspaceDirectoryV1(root,manifest);
 if(workspace===undefined)return full("manifest");
 const own=dirname(manifest),table=(()=>{try{return runtimeParseTomlV1(readFileSync(manifest,"utf8")) as Table;}catch{return undefined;}})();
 if(table===undefined)return full("manifest");
 let roots:readonly string[];
 if(selection.names.length===0){if(table.package===undefined)return full("virtual");roots=[slash(relative(root,own))];}
 else{
  const first=table.package?.name,rest=selection.names.filter(name=>name!==first),others=rest.length===0?[]:packageDirectoriesV1(root,workspace,rest);
  if(others===undefined)return full("package");
  roots=[...new Set([...table.package===undefined?[]:[slash(relative(root,own))],...others])];
 }
 const directory=resolve(input.directory??join(root,policy.directory));
 try{
  const closure=manifestClosureV1(root,roots,{scope:"package",tests:"all",memo:manifestClosureMemoV1(root,join(directory,".closures"))});
  input.signal?.throwIfAborted();
  const closed=closedWorkspaceV1({root,workspace,closure}),name=closed.digest.slice(0,policy.nameCharacters);
  if(join(directory,name,local).length>policy.maximumPathLength)return full("path");
  const made=materializeClosedWorkspaceV1(closed,directory,settleLockV1(input)),target=join(made.root,local);
  const args=[...input.args];
  if(selection.at===undefined)args.splice(1,0,"--manifest-path",target);
  else if(args[selection.at]!.startsWith("--manifest-path="))args[selection.at]="--manifest-path="+target;
  else args[selection.at]=target;
  if(!selection.locked)args.splice(1,0,"--locked");
  return Object.freeze({kind:"closed",args:Object.freeze(args),workspace:closed,generated:made.root,notice:fill(policy.texts.closed,{crates:closed.crates.length,members:closed.members.length}),rebaser:()=>rebaserV1(made.root,root),receipt:(status:number|null)=>Object.freeze({digest:closed.digest,workspace:closed.workspace,crates:closed.crates,members:closed.members,argv:Object.freeze([...args]),status})});
 }catch(error){
  if(error instanceof ClosedWorkspaceRefusalV1)return full(error.reason,error.message.slice(error.reason.length+2));
  if((error as Error)?.name==="AbortError")throw error;
  return full("closure",String((error as Error)?.message??error).slice(0,200));
 }
}

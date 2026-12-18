import {spawnSync} from "node:child_process";
import {existsSync,readFileSync,readdirSync,statSync} from "node:fs";
import {join,relative,resolve,sep} from "node:path";
import {runtimeParseTomlV1} from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/📄️parse/🟦️.ts";
import {GlobV1} from "../../../../../../../🔨️modules/⚙️runtime/🌐️glob/🟦️.ts";
import {closeCargoInvocationV1,type CloseInputV1,type RebaserV1} from "../🔌️invocation/🟦️.ts";

type Table=Record<string,any>;
const slash=(path:string)=>path.split(sep).join("/");
/** 🩹️ One workspace member Cargo cannot load, with why: its manifest is `missing`, `unreadable` (not TOML), `virtual` (no `[package]`) or `nameless`. */
export type MemberFaultV1=Readonly<{directory:string;reason:"missing"|"unreadable"|"virtual"|"nameless"}>;
/** 🧾️ The members of one workspace read one by one: the loadable packages (name, directory relative to the workspace) and the members that fail to load. */
export type TolerantMembersV1=Readonly<{packages:readonly Readonly<{name:string;directory:string}>[];faults:readonly MemberFaultV1[]}>;
/** 🔗️ A direct Cargo invocation, closed when it selects crates: the arguments to run, a rebaser factory for every text Cargo prints (absent when whole) and the notice. */
export type DirectCargoV1=Readonly<{args:readonly string[];rewrite?:()=>RebaserV1;notice?:string;closed:boolean}>;

function expand(base:string,pattern:string):readonly Readonly<{path:string;glob:boolean}>[]{
 let current=[base],glob=false;
 for(const segment of pattern.split("/").filter(part=>part&&part!==".")){
  const next:string[]=[];
  for(const directory of current){
   if(/[*?[]/u.test(segment)){
    glob=true;
    const expression=new RegExp("^"+segment.replace(/[.+^${}()|\\]/gu,"\\$&").replace(/\*/gu,"[^/]*").replace(/\?/gu,"[^/]")+"$","u");
    let names:string[]=[];try{names=readdirSync(directory);}catch{}
    for(const name of names)if(expression.test(name))next.push(join(directory,name));
   }else next.push(join(directory,segment));
  }
  current=next;
 }
 return current.map(path=>({path,glob}));
}

/** 🔎️ Reads the members of the workspace at `workspace` (an absolute directory) tolerant of every member that is missing, unreadable, virtual or nameless: those are the faults Cargo itself refuses the whole workspace for; a glob match without a manifest is not a member, as in Cargo. `undefined` when the workspace manifest itself is unreadable.
 * @see https://doc.rust-lang.org/cargo/reference/workspaces.html#the-members-and-exclude-fields */
export function tolerantMembersV1(workspace:string):TolerantMembersV1|undefined{
 let table:Table;try{table=runtimeParseTomlV1(readFileSync(join(workspace,"Cargo.toml"),"utf8")) as Table;}catch{return undefined;}
 const excluded=(Array.isArray(table.workspace?.exclude)?table.workspace.exclude:[]).filter((value:unknown):value is string=>typeof value==="string").map((value:string)=>new GlobV1(value.replace(/\/$/u,""))),patterns=(Array.isArray(table.workspace?.members)?table.workspace.members:[]).filter((value:unknown):value is string=>typeof value==="string");
 const packages:{name:string;directory:string}[]=[],faults:MemberFaultV1[]=[],seen=new Set<string>();
 const visit=(directory:string,explicit:boolean)=>{
  const local=slash(relative(workspace,directory))||".";
  if(seen.has(local)||local!=="."&&excluded.some((pattern:{match:(path:string)=>boolean})=>pattern.match(local)))return;
  seen.add(local);
  const manifest=join(directory,"Cargo.toml");
  if(!existsSync(manifest)){if(explicit)faults.push({directory:local,reason:"missing"});return;}
  try{statSync(manifest);}catch{if(explicit)faults.push({directory:local,reason:"missing"});return;}
  let parsed:Table;try{parsed=runtimeParseTomlV1(readFileSync(manifest,"utf8")) as Table;}catch{faults.push({directory:local,reason:"unreadable"});return;}
  if(parsed.package===undefined){faults.push({directory:local,reason:"virtual"});return;}
  if(typeof parsed.package?.name!=="string"){faults.push({directory:local,reason:"nameless"});return;}
  packages.push({name:parsed.package.name,directory:local});
 };
 if(table.package!==undefined&&typeof table.package?.name==="string"){seen.add(".");packages.push({name:table.package.name,directory:"."});}
 for(const pattern of patterns)for(const row of expand(workspace,pattern))visit(row.path,!row.glob);
 return {packages,faults};
}

/** 🔒️ Closes one direct Cargo spawn that would otherwise load the whole workspace: when the command selects crates, the arguments are those of the closed workspace and `rewrite` gives a rebaser for each output stream; otherwise (or when the closure cannot be derived) the arguments stay and `closed` is false.
 * @see ../🔌️invocation/🟦️.ts */
export function closeDirectCargoV1(input:CloseInputV1):DirectCargoV1{
 const answer=closeCargoInvocationV1(input);
 return answer.kind==="closed"?Object.freeze({args:answer.args,rewrite:answer.rebaser,notice:answer.notice,closed:true}):Object.freeze({args:input.args,...answer.silent?{}:{notice:answer.notice},closed:false});
}

/** 🎯️ The arguments of a whole-workspace request (`--workspace`) as the selection of every loadable member, so a member Cargo cannot load does not stop the others; the arguments unchanged when no member is broken (the whole workspace stays one Cargo run) or the command has no `--workspace`. */
export function loadableSelectionV1(args:readonly string[],members:TolerantMembersV1):readonly string[]{
 const at=args.indexOf("--workspace");
 if(at<0||members.faults.length===0||members.packages.length===0)return args;
 return [...args.slice(0,at),...members.packages.flatMap(row=>["-p",row.name]),...args.slice(at+1)];
}

/** 🔐️ Whether the lock of a workspace with broken members is current for every loadable member: the closed workspace of all loadable members settles the root lock and only drops from it, and Cargo then accepts that lock offline and locked (a generated workspace is reused by the digest of its manifest and lock, so the member manifests are checked by Cargo itself), so no `cargo update` is needed and none is possible past the broken members. `faults` lists the broken members; `current` is false when the lock must change or the closure cannot be derived. */
export function lockCurrentForLoadableV1(input:Readonly<{root:string;workspace:string;environment?:Readonly<Record<string,string|undefined>>;directory?:string;signal?:AbortSignal}>):Readonly<{current:boolean;faults:readonly MemberFaultV1[];reason?:string}>{
 const members=tolerantMembersV1(input.workspace);
 if(members===undefined||members.packages.length===0)return {current:false,faults:members?.faults??[],reason:"manifest"};
 const manifest=join(input.workspace,"Cargo.toml"),answer=closeCargoInvocationV1({root:resolve(input.root),cwd:input.workspace,args:["tree","--manifest-path",manifest,...members.packages.flatMap(row=>["-p",row.name])],...input.environment===undefined?{}:{environment:input.environment},...input.directory===undefined?{}:{directory:input.directory},...input.signal===undefined?{}:{signal:input.signal}});
 if(answer.kind!=="closed")return {current:false,faults:members.faults,reason:answer.reason};
 const target=answer.args[answer.args.indexOf("--manifest-path")+1]!,held=spawnSync("cargo",["metadata","--format-version=1","--locked","--offline","--manifest-path",target],{cwd:input.workspace,env:{...(input.environment??process.env),CARGO_NET_OFFLINE:"true"} as NodeJS.ProcessEnv,stdio:["ignore","ignore","pipe"],encoding:"utf8",...input.signal===undefined?{}:{signal:input.signal}});
 return held.status===0?{current:true,faults:members.faults}:{current:false,faults:members.faults,reason:"lock"};
}

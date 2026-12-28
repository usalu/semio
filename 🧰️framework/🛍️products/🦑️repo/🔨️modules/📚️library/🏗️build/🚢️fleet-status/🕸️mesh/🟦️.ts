import {spawn} from "node:child_process";
import {existsSync} from "node:fs";
import {join} from "node:path";
import {meshDirectoryV1,meshGateVerdictV1,meshPlatformV1,meshPolicyV1,type MeshPlatformV1} from "../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {onStreamTextV1} from "../../../../../../../🔨️modules/🏃️process/📥️capture/🔤️stream-text/🟦️.ts";

export {meshPlatformV1,type MeshPlatformV1};
/** 🌐️ The languages of the mesh command texts. */
export type MeshCommandLanguageV1="en"|"de";
/** 🧾️ One row of the reach matrix of this machine: the peer, why it is (not) reachable and the fix the product orders. */
export type MeshReachRowV1=Readonly<{originId:string;cause:string;fix:string}>;
/** 🏁️ What one launch of the mesh script ended with. */
export type MeshRunResultV1=Readonly<{status:number;stdout:string;stderr:string;error?:string}>;
/** 🔌️ Runs one program to its end, killed after `timeoutMilliseconds` or when `signal` aborts, with `input` (when given) as its whole stdin; tests replace it. */
export type MeshRunV1=(file:string,args:readonly string[],signal:AbortSignal,timeoutMilliseconds:number,input?:string)=>Promise<MeshRunResultV1>;
/** 🧭️ The parsed arguments of `repo fleet mesh`. */
export type MeshArgumentsV1=Readonly<{action:"reach"|"probe";json:boolean}|{action:"call";json:boolean;origin:string;verb:string;args:readonly string[];input?:string}>;
/** 🩺️ The verdict on one peer of `probe`. */
export type MeshProbeRowV1=Readonly<{originId:string;cause:string;fix:string;verdict:"ok"|"failed"|"skipped"|"cancelled";verb?:string;status?:number;ms?:number}>;

const policy=schema.definitions.Policy.const,messages=schema.definitions.Messages.const as Readonly<Record<string,Readonly<Record<MeshCommandLanguageV1,string>>>>;

/** 🗣️ One text of the command in one language, its `{name}` placeholders filled. */
export function meshTextV1(language:MeshCommandLanguageV1,key:string,values:Readonly<Record<string,string|number>>={}):string{
 const row=messages[key];if(row===undefined)throw Error(`mesh-text-unknown:${key}`);
 return row[language].replace(/\{(\w+)\}/gu,(_,name:string)=>String(values[name]??""));
}

/** 🔤️ Whether a cause or fix has a text of its own; an unknown word is shown as it is. */
export const meshWordTextV1=(language:MeshCommandLanguageV1,kind:"cause"|"fix",word:string):string=>messages[`${kind}.${word}`]===undefined?word:meshTextV1(language,`${kind}.${word}`);

/** 🧷️ Reads `reach|probe [--json]` and `call <origin> <verb> [args...] [--input=<json>|--input=-] [--json]` (`--input` is the request object of the verbs that read one JSON object from stdin, `-` takes it from the stdin of this command; the global `--language` is consumed here; words after `--` are verb arguments whatever they look like); every other option, a missing word or an origin that is no origin id is refused with the key of its text. */
export function meshArgumentsV1(args:readonly string[]):MeshArgumentsV1{
 const words:string[]=[];let json=false,after=false,input:string|undefined;
 for(let at=0;at<args.length;at++){
  const word=args[at]!;
  if(after)words.push(word);
  else if(word==="--")after=true;
  else if(word==="--json"){if(json)throw Error("refuse.syntax");json=true;}
  else if(word==="--input"||word.startsWith("--input=")){
   const value=word==="--input"?args[++at]:word.slice(8);
   if(input!==undefined||value===undefined)throw Error("refuse.syntax");
   input=value;
  }
  else if(word==="--language")at++;
  else if(word.startsWith("--language="))continue;
  else if(word.startsWith("-"))throw Error("refuse.syntax");
  else words.push(word);
 }
 const [action,origin,verb,...rest]=words;
 if(action==="reach"||action==="probe"){if(words.length!==1||input!==undefined)throw Error("refuse.syntax");return {action,json};}
 if(action!=="call"||origin===undefined||verb===undefined)throw Error("refuse.syntax");
 return {action,json,origin,verb,args:rest,...input===undefined?{}:{input}};
}

/** 📥️ The refusal key and values of a request body the gate verb cannot take (`undefined` when `input` is absent or one JSON object within `Policy.lost.maximumInputBytes` for a verb whose policy row says `input: json`); nothing is spawned before this holds.
 * @see ../🧬️schema/🔣️.json */
export function meshInputRefusalV1(verb:string,input:string|undefined):Readonly<{key:string;values:Readonly<Record<string,string|number>>}>|undefined{
 const rule=Object.hasOwn(meshPolicyV1.verbs,verb)?(meshPolicyV1.verbs as Record<string,{input?:string}>)[verb]:undefined,list=Object.entries(meshPolicyV1.verbs as Record<string,{enabled:boolean;input?:string}>).filter(([,row])=>row.enabled&&row.input==="json").map(([name])=>name).join(", ");
 if(input===undefined)return undefined;
 if(rule?.input!=="json")return {key:"refuse.inputVerb",values:{verb,list}};
 const limit=meshPolicyV1.lost.maximumInputBytes;
 if(Buffer.byteLength(input)>limit)return {key:"refuse.inputSize",values:{limit}};
 let value:unknown;try{value=JSON.parse(input);}catch{}
 return typeof value==="object"&&value!==null&&!Array.isArray(value)?undefined:{key:"refuse.input",values:{verb}};
}

/** 🚪️ The refusal key and values of a call the gate would refuse (`undefined` when the origin and the verb with its arguments are in the closed verb set of the mesh schema); nothing is spawned before this holds. */
export function meshCallRefusalV1(origin:string,verb:string,args:readonly string[]):Readonly<{key:string;values:Readonly<Record<string,string>>}>|undefined{
 if(!new RegExp(policy.originPattern,"u").test(origin))return {key:"refuse.origin",values:{origin}};
 const verdict=/\s/u.test([verb,...args].join(""))?{ok:false,reason:"argument-invalid"}:meshGateVerdictV1([verb,...args].join(" "));
 if(verdict.ok)return undefined;
 const list=Object.entries(meshPolicyV1.verbs as Record<string,{enabled:boolean}>).filter(([,rule])=>rule.enabled).map(([name])=>name).join(", ");
 return {key:"refuse.verb",values:{verb,reason:String(verdict.reason),list}};
}

/** 🚀️ The program and arguments that run the launch script of the mesh directory with `args`: `/bin/sh mesh.sh` or `cmd /d /c mesh.cmd`. */
export function meshLaunchV1(directory:string,platform:string,args:readonly string[],environment:NodeJS.ProcessEnv=process.env):Readonly<{file:string;args:readonly string[]}>{
 return platform==="windows"?{file:environment.ComSpec??"cmd.exe",args:["/d","/c",join(directory,policy.launcher.windows),...args]}:{file:"/bin/sh",args:[join(directory,policy.launcher.posix),...args]};
}

/** 📂️ The mesh directory of this account and whether the mesh is provisioned there (launch script and origin record present). */
export function meshInstalledV1(environment:NodeJS.ProcessEnv=process.env,platform=meshPlatformV1()):Readonly<{directory:string;script:string;provisioned:boolean}>{
 const directory=meshDirectoryV1(environment,platform),script=platform==="windows"?policy.launcher.windows:policy.launcher.posix;
 return {directory,script,provisioned:existsSync(join(directory,script))&&existsSync(join(directory,policy.launcher.origin))};
}

/** ▶️ The default runner: spawns the program with piped output, kills it at the time bound or when `signal` aborts. */
export const meshRunV1:MeshRunV1=(file,args,signal,timeoutMilliseconds,input)=>new Promise(resolve=>{
 let stdout="",stderr="",done=false;
 const finish=(result:MeshRunResultV1)=>{if(done)return;done=true;clearTimeout(timer);signal.removeEventListener("abort",stop);resolve(result);};
 const child=spawn(file,[...args],{stdio:[input===undefined?"ignore":"pipe","pipe","pipe"],windowsHide:true}),stop=()=>{child.kill("SIGTERM");},timer=setTimeout(stop,timeoutMilliseconds);
 onStreamTextV1(child.stdout,text=>{stdout+=text;});onStreamTextV1(child.stderr,text=>{stderr+=text;});
 child.on("error",error=>finish({status:127,stdout,stderr,error:error.message}));
 if(input!==undefined){child.stdin!.on("error",()=>{});child.stdin!.end(input);}
 child.on("close",code=>finish({status:code??1,stdout,stderr}));
 if(signal.aborted)stop();else signal.addEventListener("abort",stop,{once:true});
});

/** 📜️ The JSON lines a command printed; a line that is no JSON object is dropped. */
export function meshJsonLinesV1(text:string):readonly Record<string,unknown>[]{
 const rows:Record<string,unknown>[]=[];
 for(const line of text.split("\n")){const trimmed=line.trim();if(!trimmed.startsWith("{"))continue;try{rows.push(JSON.parse(trimmed) as Record<string,unknown>);}catch{}}
 return rows;
}

/** 🗺️ The reach rows a `reach` run printed. */
export const meshReachRowsV1=(stdout:string):readonly MeshReachRowV1[]=>meshJsonLinesV1(stdout).filter(row=>typeof row.originId==="string"&&typeof row.cause==="string"&&typeof row.fix==="string") as unknown as readonly MeshReachRowV1[];

/** 🩺️ Whether the probe asks the peer at all: a parked or not enrolled origin is shown, not called. */
export const meshProbesPeerV1=(row:MeshReachRowV1):boolean=>!(policy.probe.skipCauses as readonly string[]).includes(row.cause);

/** 🧮️ Probes the peers with at most `policy.probe.concurrency` calls in flight: `ping` first, `status` when it fails; `done` reports every finished peer, `signal` stops the queue and the calls in flight. */
export async function meshProbeV1(rows:readonly MeshReachRowV1[],call:(origin:string,verb:string)=>Promise<MeshRunResultV1>,signal:AbortSignal,done:(finished:number,total:number)=>void=()=>{},now:()=>number=Date.now):Promise<readonly MeshProbeRowV1[]>{
 const result:MeshProbeRowV1[]=rows.map(row=>({originId:row.originId,cause:row.cause,fix:row.fix,verdict:meshProbesPeerV1(row)?"cancelled":"skipped"}));
 const queue=rows.map((row,at)=>({row,at})).filter(item=>meshProbesPeerV1(item.row)),total=queue.length;let finished=0;
 const worker=async()=>{
  for(let item=queue.shift();item!==undefined&&!signal.aborted;item=queue.shift()){
   const started=now();let last:Readonly<{verb:string;status:number}>={verb:policy.probe.verbs[0]!,status:1};let ok:string|undefined;
   for(const verb of policy.probe.verbs){
    if(signal.aborted)break;
    const outcome=await call(item.row.originId,verb);last={verb,status:outcome.status};
    if(outcome.status===0){ok=verb;break;}
   }
   if(signal.aborted&&ok===undefined)break;
   result[item.at]={...item.row,verdict:ok===undefined?"failed":"ok",verb:ok??last.verb,status:ok===undefined?last.status:0,ms:now()-started};
   done(++finished,total);
  }
 };
 await Promise.all(Array.from({length:Math.min(policy.probe.concurrency,total)},worker));
 return result;
}

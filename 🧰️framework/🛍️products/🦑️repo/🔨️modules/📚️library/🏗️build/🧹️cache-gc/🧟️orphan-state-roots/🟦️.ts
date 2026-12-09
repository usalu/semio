import{lstatSync,readdirSync,rmSync}from"node:fs";
import{homedir}from"node:os";
import{join}from"node:path";
import{spawn}from"node:child_process";
import{MACHINE_STATE_PROTECTION_V1 as PROTECTION}from"../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import{orphanImageAttachedV1,realOrphanImagePortsV1,type OrphanImageAttachV1,type OrphanImagePortsV1}from"../🧟️orphan-images/🟦️.ts";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};

export const ORPHAN_STATE_ROOT_POLICY_V1=schema.policy;
const P=ORPHAN_STATE_ROOT_POLICY_V1;
export type OrphanStateRootReasonV1="young"|"referenced"|"held"|"holders-unknown"|"table-unknown"|"own";
export type OrphanStateRootVerdictV1=Readonly<{action:"remove"|"keep";reason:OrphanStateRootReasonV1|"stale"}>;

/** 🧟️ The decision table, first matching row wins: the state root this process works in stays, an unreadable process table keeps it, a process that mentions its path keeps it, unreadable or present holders of its volumes keep it, a write younger than the declared age keeps it, otherwise it is stale. Pure.
 * @see ./🧪️tests/🟦️.ts */
export function orphanStateRootVerdictV1(facts:Readonly<{own:boolean;table:boolean;referenced:boolean;holders:number|null;ageMs:number}>):OrphanStateRootVerdictV1{
 const keep=(reason:OrphanStateRootReasonV1):OrphanStateRootVerdictV1=>({action:"keep",reason});
 if(facts.own)return keep("own");
 if(!facts.table)return keep("table-unknown");
 if(facts.referenced)return keep("referenced");
 if(facts.holders===null)return keep("holders-unknown");
 if(facts.holders>0)return keep("held");
 if(facts.ageMs<P.minimumAgeMilliseconds)return keep("young");
 return{action:"remove",reason:"stale"};
}

/** 🧟️ The newest modification time below a state root outside the mount points of its attached images (the files inside a mounted image change with every build, the image files and receipts do not unless it is used), within the entry budget; `0` for an empty root. */
export function newestWriteV1(root:string,skip:ReadonlySet<string>,budget:number=P.entryBudget):number{
 let newest=0,left=budget;const stack=[root];
 while(stack.length>0&&left>0){
  const current=stack.pop()!;let stats;try{stats=lstatSync(current);}catch{continue;}
  newest=Math.max(newest,stats.mtimeMs);
  if(!stats.isDirectory()||skip.has(current))continue;
  try{for(const name of readdirSync(current)){stack.push(join(current,name));left--;}}catch{}
 }
 return newest;
}

export type OrphanStateRootPortsV1=Readonly<{
 base():string;
 roots(base:string):readonly string[];
 attached():Promise<readonly OrphanImageAttachV1[]|null>;
 commands():Promise<readonly string[]|null>;
 holders(mounts:readonly string[]):Promise<number|null>;
 newestWrite(root:string,skip:ReadonlySet<string>):number;
 detach(device:string,force:boolean):Promise<boolean>;
 remove(root:string):void;
 own():string|undefined;
 now():number;
}>;
export type OrphanStateRootRowV1=Readonly<{root:string;images:number;result:"removed"|"kept"|"failed"|"would-remove";reason:string}>;

/** 🧟️ Collects the orphan machine state roots: every directory of the state base named like an identity is judged; a stale one has its attached images detached (polite, then by force when no holder appeared) and, when none stays attached, is removed with everything below it. At most `maximumRoots` per sweep; a dry run only names them.
 * @see ./🧪️tests/🟦️.ts */
export async function sweepOrphanStateRootsV1(ports:OrphanStateRootPortsV1,options:Readonly<{dryRun:boolean;signal?:AbortSignal}>):Promise<readonly OrphanStateRootRowV1[]>{
 const base=ports.base(),pattern=new RegExp(P.idPattern,"u"),rows:OrphanStateRootRowV1[]=[];
 const table=await ports.attached(),commands=await ports.commands();
 let taken=0;
 for(const name of ports.roots(base)){
  options.signal?.throwIfAborted();
  if(!pattern.test(name))continue;
  const root=join(base,name),prefix=root+"/",images=(table??[]).filter(row=>row.image.startsWith(prefix)),mounts=images.flatMap(row=>row.mounts);
  const holders=table===null?null:images.length===0?0:await ports.holders(mounts);
  const verdict=orphanStateRootVerdictV1({own:ports.own()===root||ports.own()?.startsWith(prefix)===true,table:table!==null&&commands!==null,referenced:(commands??[]).some(line=>line.includes(root)),holders,ageMs:ports.now()-ports.newestWrite(root,new Set(mounts))});
  if(verdict.action==="keep"){rows.push({root,images:images.length,result:"kept",reason:verdict.reason});continue;}
  if(taken>=P.maximumRoots){rows.push({root,images:images.length,result:"kept",reason:"limit"});continue;}
  taken++;
  if(options.dryRun){rows.push({root,images:images.length,result:"would-remove",reason:"stale"});continue;}
  let failed=false;
  for(const image of images){
   if(image.device===undefined){failed=true;break;}
   if(await ports.detach(image.device,false))continue;
   const again=await ports.holders(image.mounts);
   if(again!==0||!await ports.detach(image.device,true)){failed=true;break;}
  }
  if(failed){rows.push({root,images:images.length,result:"failed",reason:"detach-failed"});continue;}
  const after=await ports.attached();
  if(after===null||after.some(row=>row.image.startsWith(prefix))){rows.push({root,images:images.length,result:"failed",reason:"still-attached"});continue;}
  try{ports.remove(root);rows.push({root,images:images.length,result:"removed",reason:"stale"});}catch(error){rows.push({root,images:images.length,result:"failed",reason:String((error as Error)?.message??error).slice(0,120)});}
 }
 return Object.freeze(rows);
}

const read=(program:string,args:readonly string[],signal?:AbortSignal):Promise<string|null>=>new Promise(done=>{
 let out="";
 try{
  const child=spawn(program,[...args],{stdio:["ignore","pipe","ignore"],windowsHide:true,timeout:P.commandMilliseconds,killSignal:"SIGKILL",...signal===undefined?{}:{signal}});
  child.stdout.on("data",chunk=>{out=(out+String(chunk)).slice(-16777216);});
  child.on("error",()=>done(null));
  child.on("close",code=>done(code===0?out:null));
 }catch{done(null);}
});

/** 🧟️ The machine as the sweep asks it: macOS only; the state base below the home directory, the attach table and detaching of the orphan-image sweep (`hdiutil` only), the process table by `ps` and the holders by `lsof`. */
export function realOrphanStateRootPortsV1(options:Readonly<{signal?:AbortSignal;own?:string;home?:string}>={}):OrphanStateRootPortsV1{
 const images:OrphanImagePortsV1=realOrphanImagePortsV1(options.signal);
 return Object.freeze({
  base:()=>join(options.home??homedir(),PROTECTION.stateFolder),
  roots:base=>{try{return readdirSync(base);}catch{return[];}},
  attached:async()=>process.platform==="darwin"?images.attached():null,
  commands:async()=>{const out=await read("ps",["-axww","-o","command="],options.signal);return out===null?null:out.split("\n");},
  holders:mounts=>images.holders(mounts),
  newestWrite:(root,skip)=>newestWriteV1(root,skip),
  detach:(device,force)=>images.detach(device,force),
  remove:root=>{rmSync(root,{recursive:true,force:true});},
  own:()=>options.own,
  now:Date.now,
 });
}

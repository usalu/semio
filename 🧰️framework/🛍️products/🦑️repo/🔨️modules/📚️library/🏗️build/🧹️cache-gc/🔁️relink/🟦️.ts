import{cpSync,lstatSync,mkdirSync,readdirSync,readlinkSync,realpathSync,renameSync,rmSync,symlinkSync}from"node:fs";
import{basename,dirname,join,relative,resolve,sep}from"node:path";
import{formatDiskBytesV1}from"../../../../../../../🔨️modules/🏃️process/🏗️build/💽️disk/🟦️.ts";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};

/** 🔁️ The declared caps of the replacement that lets a linked image retire. */
export const RELINK_POLICY_V1=schema.definitions.Policy.const;
const M=schema.definitions.Messages.const as Readonly<Record<string,Readonly<{en:string;de:string}>>>;
const say=(key:string,values:Readonly<Record<string,string|number>>):string=>(["en","de"] as const).map(language=>Object.entries(values).reduce((text,[name,value])=>text.replaceAll(`{${name}}`,String(value)),M[key]![language])).join(" / ");

/** 🔬️ One process that holds a file below the image: its id and command. */
export type RelinkHolderV1=Readonly<{pid:number;command:string;path:string}>;
/** 🔬️ The processes of `lsof -F pcn` text that hold a name below one of the roots, never `ownPid`: the consumer inventory. Pure.
 * @see ./🧪️tests/🟦️.ts */
export function relinkHoldersFromLsofV1(text:string,roots:readonly string[],ownPid:number):readonly RelinkHolderV1[]{
 const rows:RelinkHolderV1[]=[];let pid=0,command="";
 for(const line of text.split("\n")){
  const tag=line[0],rest=line.slice(1);
  if(tag==="p"){pid=Number(rest);command="";}
  else if(tag==="c")command=rest;
  else if(tag==="n"&&pid!==ownPid&&pid>0&&roots.some(root=>rest===root||rest.startsWith(root+"/"))&&!rows.some(row=>row.pid===pid))rows.push({pid,command,path:rest});
 }
 return rows;
}

/** 🔁️ What the relink needs from the machine; every effect is a port so the order is tested without an image. */
export type RelinkPortsV1=Readonly<{
 target():string|undefined;
 measure(target:string,maximum:number):number|"over";
 holders():readonly RelinkHolderV1[];
 build(target:string,replacement:string,signal:AbortSignal):Promise<void>;
 verify(target:string,replacement:string):boolean;
 swap(replacement:string):boolean;
 discard(replacement:string):void;
 retire():Promise<string>;
}>;
/** 🔁️ `relinked-retired` or `relinked-kept` (the link moved, the image stayed with the reason) or `kept` with the reason: the link is only ever moved after the replacement verified and the inventory showed no holder. */
export type RelinkOutcomeV1=Readonly<{result:"relinked-retired"|"relinked-kept"|"kept";reason:string;message:string}>;

/** 🔁️ Retires an image that a live link points into: inventory (no holder), bounded measure, build the replacement outside the image, verify it, swap the link atomically, inventory again, then retire. A failure before the swap leaves the link and the image as they were.
 * @see ./🧪️tests/🟦️.ts */
export async function relinkAndRetireV1(input:Readonly<{partition:string;link:string;replacement:string;ports:RelinkPortsV1;signal:AbortSignal}>):Promise<RelinkOutcomeV1>{
 const{ports,partition}=input,cap=RELINK_POLICY_V1.maximumBytes,target=ports.target();
 if(target===undefined)return{result:"kept",reason:"no-link",message:""};
 const first=ports.holders();
 if(first.length>RELINK_POLICY_V1.heldMaximum)return{result:"kept",reason:"held",message:say("held",{partition,count:first.length,holders:first.slice(0,4).map(row=>`${row.command} ${row.pid}`).join(", ")})};
 const bytes=ports.measure(target,cap);
 if(bytes==="over")return{result:"kept",reason:"too-big",message:say("too-big",{partition,bytes:">"+formatDiskBytesV1(cap),cap:formatDiskBytesV1(cap)})};
 try{
  await ports.build(target,input.replacement,input.signal);
  if(!ports.verify(target,input.replacement))throw Error("the replacement does not equal its source");
 }catch(error){ports.discard(input.replacement);return{result:"kept",reason:"failed",message:say("failed",{partition,message:String((error as Error)?.message??error).slice(0,200)})};}
 if(!ports.swap(input.replacement)){ports.discard(input.replacement);return{result:"kept",reason:"unsupported",message:say("unsupported",{partition})};}
 const message=say("relinked",{partition,link:input.link,replacement:input.replacement,bytes:formatDiskBytesV1(bytes)});
 if(ports.holders().length>RELINK_POLICY_V1.heldMaximum)return{result:"relinked-kept",reason:"held",message};
 const done=await ports.retire();
 return done==="retired"?{result:"relinked-retired",reason:done,message}:{result:"relinked-kept",reason:done,message};
}

/** 🔁️ Swaps the link to a new target in one rename: a sibling link is made first and renamed over the old one, so a reader sees the old or the new target, never none. `false` where the platform refuses to rename over a link (Windows). */
export function swapLinkAtomicV1(link:string,target:string):boolean{
 if(process.platform==="win32")return false;
 const temporary=`${link}.relink-${process.pid}`;
 try{rmSync(temporary,{force:true});symlinkSync(target,temporary);renameSync(temporary,link);return true;}
 catch(error){try{rmSync(temporary,{force:true});}catch{}throw error;}
}

/** 📏️ The bytes of a tree, `"over"` once it passes the cap or the entry bound. */
export function relinkTreeBytesV1(root:string,maximum:number,maximumEntries:number=RELINK_POLICY_V1.maximumEntries):number|"over"{
 let bytes=0,entries=0;const stack=[root];
 while(stack.length>0){
  const current=stack.pop()!,status=lstatSync(current);
  if(++entries>maximumEntries)return"over";
  if(status.isDirectory())for(const name of readdirSync(current))stack.push(join(current,name));
  else{bytes+=status.size;if(bytes>maximum)return"over";}
 }
 return bytes;
}

/** 🧷️ Checks a bounded copied tree and verifies that every link keeps its resolved dependency after image retirement. */
function verifyRelinkTreeV1(target:string,replacement:string,imageRoots:readonly string[]):boolean{
 const source=realpathSync(target),copy=realpathSync(replacement),pending=[""];
 let entries=0;
 while(pending.length){
  if(++entries>RELINK_POLICY_V1.maximumEntries)return false;
  const member=pending.pop()!,before=join(source,member),after=join(copy,member),original=lstatSync(before),relocated=lstatSync(after);
  if(original.isDirectory()){
   if(!relocated.isDirectory())return false;
   const names=readdirSync(before).sort();
   if(names.join("\0")!==readdirSync(after).sort().join("\0"))return false;
   for(const name of names)pending.push(join(member,name));
  }else if(original.isSymbolicLink()){
   if(!relocated.isSymbolicLink())return false;
   const resolved=realpathSync(before),actual=realpathSync(after);
   const expected=relinkInsideV1(resolved,source)?join(copy,relative(source,resolved)):resolved;
   if(actual!==expected||imageRoots.some(root=>relinkInsideV1(actual,root)))return false;
  }else if(!original.isFile()||!relocated.isFile()||original.size!==relocated.size)return false;
 }
 return true;
}

/** 🔁️ Copies and verifies the dependency tree before atomically swapping its link. */
export function realRelinkPortsV1(input:Readonly<{link:string;imageRoots:readonly string[];retire():Promise<string>;lsof?():string}>):RelinkPortsV1{
 const{link}=input;
 return Object.freeze({
  target:()=>{try{return lstatSync(link).isSymbolicLink()?resolve(dirname(link),readlinkSync(link)):undefined;}catch{return undefined;}},
  measure:relinkTreeBytesV1,
  holders:()=>relinkHoldersFromLsofV1(input.lsof?.()??"",input.imageRoots,process.pid),
  build:async(target,replacement)=>{mkdirSync(dirname(replacement),{recursive:true});cpSync(target,replacement,{recursive:true,verbatimSymlinks:true,preserveTimestamps:true,errorOnExist:true,force:false});},
  verify:(target,replacement)=>{try{return verifyRelinkTreeV1(target,replacement,input.imageRoots);}catch{return false;}},
  swap:replacement=>swapLinkAtomicV1(link,replacement),
  discard:replacement=>{try{rmSync(replacement,{recursive:true,force:true});}catch{}},
  retire:input.retire,
 });
}
/** 🔁️ Where the replacement of a link lives: next to the image directory (never below it), named by the policy prefix and the clock. */
export const relinkReplacementV1=(imageDirectory:string,partition:string,at:number):string=>join(dirname(resolve(imageDirectory)),`${RELINK_POLICY_V1.replacementPrefix}${partition}-${at}`,basename(RELINK_POLICY_V1.linkName));
export const relinkInsideV1=(path:string,root:string):boolean=>(resolve(path)+sep).startsWith(resolve(root)+sep);

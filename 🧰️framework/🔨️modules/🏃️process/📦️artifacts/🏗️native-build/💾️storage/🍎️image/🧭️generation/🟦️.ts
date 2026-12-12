import{AsyncLocalStorage}from"node:async_hooks";
import{appendFileSync,lstatSync,readdirSync,readFileSync,rmSync,statSync}from"node:fs";
import{basename,dirname,join}from"node:path";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};
/** 🧭️ The authored rule of generation-indexed image mounts.
 * @see ./🧬️schema/🔣️.json */
export const NATIVE_IMAGE_GENERATION_V1=Object.freeze({...schema.definitions.Rule.const});
/** 📒️ One line of the generation ledger: a generation was opened (it becomes the current one and every other current generation starts draining) or retired. */
export type NativeImageGenerationEventV1=Readonly<{type:"opened"|"retired";generation:number;capacityBytes?:number;atMs?:number}>;
/** 🧭️ What to do next with the generations of one partition image: the generation openers resolve (`null` before the first), the draining ones, the mount name of every live generation and at most one action. */
export type NativeImageGenerationPlanV1=Readonly<{current:number|null;draining:readonly number[];mounts:Readonly<Record<string,string>>;action:Readonly<{kind:"none"}|{kind:"open";generation:number;capacityBytes:number}|{kind:"retire";generation:number}>}>;
/** 🏷️ The directory suffix of a generation: empty for generation 0 (today's exact path), `.g<generation>` for the others. Pure and language-agnostic. */
export const nativeImageGenerationSuffixV1=(generation:number):string=>generation===0?"":`${NATIVE_IMAGE_GENERATION_V1.directorySuffix}${generation}`;
/** 📁️ The image directory of one generation of the partition declared at `directory`. */
export const nativeImageGenerationDirectoryV1=(directory:string,generation:number):string=>directory+nativeImageGenerationSuffixV1(generation);
/** 📒️ The ledger file of the partition declared at `directory`, beside it and outside every generation. */
export const nativeImageGenerationLedgerPathV1=(directory:string):string=>directory+NATIVE_IMAGE_GENERATION_V1.ledgerSuffix;
/** 📖️ Reads the ledger; a missing file is no event and a torn or foreign line is skipped (the ledger is append-only, one JSON event per line). */
export function readNativeImageGenerationEventsV1(directory:string):readonly NativeImageGenerationEventV1[]{
 let text:string;try{text=readFileSync(nativeImageGenerationLedgerPathV1(directory),"utf8");}catch{return[];}
 const events:NativeImageGenerationEventV1[]=[];
 for(const line of text.split("\n")){
  if(!line)continue;let row:unknown;try{row=JSON.parse(line);}catch{continue;}
  const event=row as NativeImageGenerationEventV1;
  if(event&&(event.type==="opened"||event.type==="retired")&&Number.isInteger(event.generation)&&event.generation>=0)events.push(event);
 }
 return events;
}
/** ✍️ Appends one event with a single append of one line (atomic for the line sizes used here). */
export function appendNativeImageGenerationEventV1(directory:string,event:NativeImageGenerationEventV1):void{appendFileSync(nativeImageGenerationLedgerPathV1(directory),JSON.stringify(event)+"\n");}
/** 🔎️ The directory a new opener of the partition declared at `directory` takes: the current generation, and `directory` itself while no ledger exists or generation 0 is current, so old and new code agree until a replacement is opened. */
export function nativeImageGenerationCurrentDirectoryV1(directory:string):string{const pin=pinned.getStore()?.get(directory);if(pin!==undefined)return nativeImageGenerationDirectoryV1(directory,pin);const current=nativeImageGenerationResolveV1(readNativeImageGenerationEventsV1(directory));return nativeImageGenerationDirectoryV1(directory,current??0);}
/** 🧭️ Folds the ledger and decides one step, pure: the current generation is where every new opener goes; a generation that is current and above `capBytes` (a mounted image above the cap never returns its blocks) is replaced by opening the next generation within the cap, sized for `wantBytes`, while no other generation drains; a draining generation without a holder is retired. A retirement outranks an opening, so one generation drains at a time and the old image goes the moment its last holder releases, with no quiescent moment and no queue in front of anybody. Language-agnostic.
 * @see ./🧪️tests/🐍️oracle/🐍️.py */
export function nativeImageGenerationPlanV1(input:Readonly<{events:readonly NativeImageGenerationEventV1[];holders:Readonly<Record<string,number>>;capBytes:number;wantBytes:number}>):NativeImageGenerationPlanV1{
 const rule=NATIVE_IMAGE_GENERATION_V1,live=new Map<number,{state:"current"|"draining";capacityBytes:number}>();let highest=-1;
 for(const event of input.events){
  if(event.type==="opened"){for(const row of live.values())if(row.state==="current")row.state="draining";live.set(event.generation,{state:"current",capacityBytes:event.capacityBytes??0});highest=Math.max(highest,event.generation);}
  else live.delete(event.generation);
 }
 const generations=[...live.keys()].sort((left,right)=>left-right),current=generations.filter(generation=>live.get(generation)!.state==="current").at(-1)??null,draining=generations.filter(generation=>live.get(generation)!.state==="draining");
 const mounts=Object.fromEntries(generations.map(generation=>[String(generation),nativeImageGenerationSuffixV1(generation)]));
 const retire=draining.find(generation=>(input.holders[String(generation)]??0)===0);
 if(retire!==undefined)return Object.freeze({current,draining,mounts,action:{kind:"retire" as const,generation:retire}});
 const align=rule.alignBytes,cap=Math.floor(input.capBytes/align)*align,capacityBytes=Math.min(cap,Math.max(align,Math.ceil(input.wantBytes/align)*align));
 if(current===null&&draining.length===0)return Object.freeze({current,draining,mounts,action:{kind:"open" as const,generation:highest+1,capacityBytes}});
 if(current!==null&&live.get(current)!.capacityBytes>input.capBytes&&draining.length<rule.maximumDraining)return Object.freeze({current,draining,mounts,action:{kind:"open" as const,generation:highest+1,capacityBytes}});
 return Object.freeze({current,draining,mounts,action:{kind:"none" as const}});
}
/** 🔎️ The generation a new opener resolves when it takes its lease, `undefined` before the first generation: the highest one that is current. Pure. */
export const nativeImageGenerationResolveV1=(events:readonly NativeImageGenerationEventV1[]):number|undefined=>nativeImageGenerationPlanV1({events,holders:{},capBytes:Number.MAX_SAFE_INTEGER,wantBytes:0}).current??undefined;
const pinned=new AsyncLocalStorage<ReadonlyMap<string,number>>();
/** 📌️ Runs `body` with the partition declared at `directory` resolved to one given generation instead of the current one, for everything the body awaits: how a draining generation is inspected and retired with the machinery that only knows the declared partition. Nests. */
export const withNativeImageGenerationV1=<T>(directory:string,generation:number,body:()=>T):T=>pinned.run(new Map([...pinned.getStore()??[],[directory,generation]]),body);

/** 🗑️ The sibling directory names of a declared partition `leaf` that are leftovers: `<leaf>.<kind>-…` of the authored kinds and `<leaf>.g<n>` of a generation the ledger does not list as live. Pure and language-agnostic.
 * @see ./🧪️tests/🐍️.py */
export function nativeImageAsideNamesV1(leaf:string,names:readonly string[],events:readonly NativeImageGenerationEventV1[]):readonly string[]{
 const live=new Set<number>();for(const event of events)if(event.type==="opened")live.add(event.generation);else live.delete(event.generation);
 const prefix=leaf+".",kinds=schema.definitions.AsideRule.const.kinds;
 return names.filter(name=>{
  if(!name.startsWith(prefix))return false;const tail=name.slice(prefix.length);
  if(kinds.some(kind=>tail.startsWith(kind+"-")))return true;
  return /^g\d+$/u.test(tail)&&!live.has(Number(tail.slice(1)));
 }).sort();
}
/** 🏷️ The canonical name to rename an image directory aside to, which the reclaimer recognises: `<directory>.<kind>-<stamp>`. Anything that sets an image directory aside must use it. */
export const nativeImageAsideNameV1=(directory:string,kind:"retired"|"relocated",stamp:string):string=>`${directory}.${kind}-${stamp}`;
/** 🗑️ One leftover image directory: where it is, the bytes it still holds on the host and whether an image is mounted in it (a mounted one is never touched). */
export type NativeImageAsideV1=Readonly<{directory:string;allocatedBytes:number;mounted:boolean}>;
const allocatedBytesV1=(path:string,budget:{entries:number}):number=>{
 let total=0;
 try{
  const row=lstatSync(path);total+=row.blocks*512;
  if(row.isDirectory()&&!row.isSymbolicLink())for(const name of readdirSync(path)){if(--budget.entries<0)break;total+=allocatedBytesV1(join(path,name),budget);}
 }catch{}
 return total;
};
/** 🔎️ Finds the leftovers beside every declared partition directory in `bases` (generation 0 directories), reading each ledger, with their host bytes and whether they are mounted. Never throws. */
export function surveyNativeImageAsidesV1(bases:readonly string[]):readonly NativeImageAsideV1[]{
 const out:NativeImageAsideV1[]=[],seen=new Set<string>();
 for(const base of bases){
  let names:string[];try{names=readdirSync(dirname(base));}catch{continue;}
  for(const name of nativeImageAsideNamesV1(basename(base),names,readNativeImageGenerationEventsV1(base))){
   const directory=join(dirname(base),name);if(seen.has(directory))continue;seen.add(directory);
   let mounted=false;try{mounted=statSync(join(directory,"m")).dev!==statSync(directory).dev;}catch{}
   out.push({directory,allocatedBytes:allocatedBytesV1(directory,{entries:200000}),mounted});
  }
 }
 return out;
}
/** 🔌️ How a leftover is held and removed. */
export type NativeImageAsideReapPortsV1=Readonly<{hold(directory:string):Promise<(()=>void)|undefined>;remove(directory:string):void}>;
/** 🗑️ What the reaper did with one leftover: `reaped`, `held` (a lease still holds its image resource) or `mounted`. */
export type NativeImageAsideReapV1=Readonly<{directory:string;allocatedBytes:number;result:"reaped"|"held"|"mounted"|"failed";message?:string}>;
/** 🗑️ Deletes every unmounted leftover that nothing holds, without waiting: a mounted one is left, a held one is retried at the next pass. A failure of one never stops the others. */
export async function reapNativeImageAsidesV1(asides:readonly NativeImageAsideV1[],ports:NativeImageAsideReapPortsV1):Promise<readonly NativeImageAsideReapV1[]>{
 const out:NativeImageAsideReapV1[]=[];
 for(const aside of asides){
  const base={directory:aside.directory,allocatedBytes:aside.allocatedBytes};
  if(aside.mounted){out.push({...base,result:"mounted"});continue;}
  try{
   const release=await ports.hold(aside.directory);
   if(release===undefined){out.push({...base,result:"held"});continue;}
   try{ports.remove(aside.directory);out.push({...base,result:"reaped"});}finally{release();}
  }catch(error){out.push({...base,result:"failed",message:String((error as Error)?.message??error).slice(0,300)});}
 }
 return out;
}
/** 🗑️ The default removal: the whole tree, forced. */
export const removeNativeImageAsideV1=(directory:string):void=>rmSync(directory,{recursive:true,force:true});

/** 🧯️ What the physical retirement of a drained generation does, pure: `gone`, `held` (a lane, an open file, a compiler or a lease below it), `detach` (mounted and unheld) or `remove` (unmounted and unheld). The ledger may record the generation as retired only after `gone` or a finished detach and remove.
 * @see ./🧪️tests/🐍️.py */
export function nativeImageGenerationRetireVerdictV1(input:Readonly<{exists:boolean;mounted:boolean;lanes:number;openFiles:boolean;compilers:boolean;leased:boolean}>):"gone"|"held"|"detach"|"remove"{
 if(!input.exists)return "gone";
 if(input.lanes>0||input.openFiles||input.compilers||input.leased)return "held";
 return input.mounted?"detach":"remove";
}
/** 🧯️ Retires the directory of a drained generation through its ports: the verdict is taken first and re-taken after the detach (nothing may have opened it meanwhile); `retired` only when the directory is gone. */
export async function retireNativeImageGenerationDirectoryV1(ports:Readonly<{facts():Parameters<typeof nativeImageGenerationRetireVerdictV1>[0];detach():Promise<boolean>;remove():void}>):Promise<"retired"|"held">{
 const first=nativeImageGenerationRetireVerdictV1(ports.facts());
 if(first==="gone")return "retired";
 if(first==="held")return "held";
 if(first==="detach"&&!await ports.detach())return "held";
 if(nativeImageGenerationRetireVerdictV1({...ports.facts(),mounted:false})==="held")return "held";
 ports.remove();
 return "retired";
}

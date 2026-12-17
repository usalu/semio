import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import budgetPolicy from "../../🔒️enforcement/📦️budget/🔣️policy.json" with {type:"json"};
import {cacheTextV1,formatCacheBytesV1,type CacheLanguageV1} from "../🟦️.ts";
import {headroomReserveBytesV1} from "../../../🦀️cargo/🗃️unit-cache/🧹️gc/🏦️headroom/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import policy from "./🔣️policy.json" with {type:"json"};

/** 🏬️ One store of the machine budget: a whole image partition or everything cached outside the images; `admitsCommands` marks the image whose build commands reserve their expected writes in it (the image headroom admission), so its quota leaves that room free. */
export type MachineStoreV1=Readonly<{id:string;partition?:string;loose?:true;admitsCommands?:true;weightBasisPoints:number;floorBytes:number;headroomBasisPoints:number;purpose:Readonly<Record<CacheLanguageV1,string>>}>;
/** 👯️ One place where identical large files are looked for and replaced by copy-on-write clones. */
export type MachineDedupeV1=Readonly<{id:string;partition:string;directory?:string;minimumBytes:number;quietMs:number;maximumFiles:number}>;
/** 🎚️ The closed machine disk budget policy. */
export type MachinePolicyV1=Readonly<{version:1;defaultTotalBytes:number;environment:string;file:string;hostFreeFloorBytes:number;hostFreeFloorPercent?:number;hostReserveBytes?:number;hostReservePercent?:number;hostSharePercent?:number;alignBytes:number;toleranceBytes:number;stores:readonly MachineStoreV1[];dedupe:readonly MachineDedupeV1[]}>;
/** 🧭️ Where the total of this machine came from, strongest source first. */
export type MachineSourceV1="argument"|"environment"|"file"|"default";
/** 💰️ The resolved total in bytes and its source. */
export type MachineTotalV1=Readonly<{bytes:number;source:MachineSourceV1}>;
/** 📥️ What one store holds right now; `envelopeBytes` is the fixed size of an image, `allocatedBytes` the bytes the host really holds for it (freed blocks inside a raw image are never returned, so this can be far above the used bytes and counts in the footprint), `evictableBytes` what a collector may free without touching a holder (null: unknown, everything counts). */
export type MachineUseV1=Readonly<{id:string;usedBytes:number;envelopeBytes:number|null;evictableBytes:number|null;allocatedBytes?:number|null}>;
/** 📤️ The plan of one store: its share of the total, what must go, what cannot go and the image size that would fit. */
export type MachineStorePlanV1=Readonly<{id:string;usedBytes:number;demandBytes:number;quotaBytes:number;contentLimitBytes:number;excessBytes:number;evictBytes:number;blockedBytes:number;envelopeBytes:number|null;resizeToBytes:number|null;state:"within"|"evict"|"blocked"}>;
/** 🧮️ The plan of the whole machine. */
export type MachinePlanV1=Readonly<{version:1;totalBytes:number;effectiveTotalBytes:number;reserveBytes:number;hostBudgetBytes:number|null;pressureBytes:number;usedBytes:number;footprintBytes:number;overBytes:number;evictBytes:number;blockedBytes:number;converged:boolean;stores:readonly MachineStorePlanV1[]}>;
/** 🏷️ One member of a quota split. */
export type MachineShareV1=Readonly<{id:string;weight:number;floor:number;demand:number}>;

const refuse=(key:string,variables:Readonly<Record<string,string|number>>={}):never=>{throw Error(cacheTextV1("en",key,variables)+"\n"+cacheTextV1("de",key,variables));};
const UNITS:Readonly<Record<string,number>>={"":1,B:1,K:1024,KIB:1024,M:1024**2,MIB:1024**2,G:1024**3,GIB:1024**3,T:1024**4,TIB:1024**4};
const ceilDiv=(value:bigint,divisor:bigint):bigint=>(value+divisor-1n)/divisor;

/** 📋️ Validates the machine budget policy: closed schema, unique stores, weights that add up to the whole, floors that fit the default total and partitions that exist. */
export function readMachinePolicyV1(value:unknown,partitions:Readonly<Record<string,unknown>>=budgetPolicy.partitions,platform=process.platform):MachinePolicyV1{
 const errors=validateJsonSchemaSubset(schema,value);if(errors.length)refuse("machine.policy.schema",{reason:String(errors[0])});
 const document=value as MachinePolicyV1,ids=new Set<string>(),owned=new Set<string>();let weights=0,floors=0,loose=0;
 for(const store of document.stores){
  if(ids.has(store.id))refuse("machine.policy.store",{id:store.id});ids.add(store.id);
  if((store.partition===undefined)===(store.loose===undefined))refuse("machine.policy.storeKind",{id:store.id});
  if(store.partition!==undefined){if((!Object.hasOwn(partitions,store.partition)&&store.partition!=="darwinCompilerParent")||owned.has(store.partition))refuse("machine.policy.partition",{partition:store.partition});owned.add(store.partition);}else loose++;
  weights+=store.weightBasisPoints;floors+=store.floorBytes;
 }
 const targets=new Set<string>();
 for(const target of document.dedupe){if(targets.has(target.id))refuse("machine.policy.target",{id:target.id});targets.add(target.id);if(!owned.has(target.partition)||!Object.hasOwn(partitions,target.partition)||target.directory?.split("/").some(part=>part==="."||part===".."))refuse("machine.policy.targetShape",{id:target.id});}
 if(weights!==10000)refuse("machine.policy.weights",{weights});
 if(loose>1)refuse("machine.policy.loose");
 for(const partition of Object.keys(partitions))if(!owned.has(partition))refuse("machine.policy.orphan",{partition});
 if(floors>document.defaultTotalBytes||(document.hostReserveBytes??document.hostFreeFloorBytes)<document.hostFreeFloorBytes)refuse("machine.policy.floors");
 const compilerParent=document.stores.find(store=>store.partition==="darwinCompilerParent");
 if(!compilerParent)return Object.freeze(document);
 if(loose!==1)refuse("machine.policy.loose");
 if(platform==="darwin"&&Object.hasOwn(partitions,"darwinCompilerParent"))return Object.freeze(document);
 const stores=document.stores.filter(store=>store!==compilerParent).map(store=>store.loose?Object.freeze({...store,weightBasisPoints:store.weightBasisPoints+compilerParent.weightBasisPoints}):store);
 return Object.freeze({...document,stores:Object.freeze(stores)});

}

let memo:MachinePolicyV1|undefined;
/** 📜️ The authored machine budget policy, validated once. */
export function machinePolicyV1():MachinePolicyV1{return memo??=readMachinePolicyV1(policy);}

/** 🔢️ Reads a byte count written as an integer or with a binary unit (`40GiB`, `40G`, `512 MiB`); anything else is refused in both languages. */
export function parseMachineBytesV1(value:string|number):number{
 if(typeof value==="number"){if(Number.isSafeInteger(value)&&value>=0)return value;return refuse("machine.error.size",{value:String(value)});}
 const match=/^([0-9]+(?:\.[0-9]+)?)\s*([A-Za-z]*)$/u.exec(value.trim()),unit=match?UNITS[match[2]!.toUpperCase()]:undefined;
 if(!match||unit===undefined)return refuse("machine.error.size",{value});
 const bytes=Math.round(Number(match[1])*unit);if(!Number.isSafeInteger(bytes))return refuse("machine.error.size",{value});
 return bytes;
}

/** 🧾️ Resolves the total of this machine: an explicit argument beats the environment, which beats the machine file, which beats the default; a total below the floors is refused. */
export function resolveMachineTotalV1(input:Readonly<{argument?:string;environment?:Readonly<Record<string,string|undefined>>;fileText?:string}>,declared:MachinePolicyV1=machinePolicyV1()):MachineTotalV1{
 let bytes:number,source:MachineSourceV1;
 const fromEnvironment=input.environment?.[declared.environment];
 if(input.argument!==undefined){bytes=parseMachineBytesV1(input.argument);source="argument";}
 else if(fromEnvironment!==undefined&&fromEnvironment!==""){bytes=parseMachineBytesV1(fromEnvironment);source="environment";}
 else if(input.fileText!==undefined){
  let parsed:unknown;try{parsed=JSON.parse(input.fileText);}catch{return refuse("machine.error.file",{file:declared.file});}
  if(validateJsonSchemaSubset(schema.$defs.machineFile,parsed,schema).length)return refuse("machine.error.file",{file:declared.file});
  const declaredTotal=(parsed as {totalBytes?:string|number}).totalBytes;
  bytes=declaredTotal===undefined?declared.defaultTotalBytes:parseMachineBytesV1(declaredTotal);source=declaredTotal===undefined?"default":"file";
 }else{bytes=declared.defaultTotalBytes;source="default";}
 const floors=declared.stores.reduce((sum,store)=>sum+store.floorBytes,0);
 if(bytes<floors)return refuse("machine.error.floors",{total:formatCacheBytesV1(bytes),floors:formatCacheBytesV1(floors)});
 return Object.freeze({bytes,source});
}

/**
 * ⚖️ Pure weighted max-min fair split of a total over members with floors and demands.
 * Every member first gets its floor; the rest is shared by weight, a member whose demand is met keeps exactly max(floor, demand) and hands the surplus on; the split of the last round is exact (largest remainder, ties by id). With `spare` the total left once every demand is met is shared by weight as growth room, so the quotas always add up to the total.
 */
export function splitMachineBudgetV1(totalBytes:number,members:readonly MachineShareV1[],spare:boolean):ReadonlyMap<string,number>{
 const quota=new Map<string,bigint>(members.map(member=>[member.id,BigInt(member.floor)]));
 let remaining=BigInt(totalBytes)-[...quota.values()].reduce((sum,value)=>sum+value,0n);
 if(remaining<0n)return refuse("machine.error.floors",{total:formatCacheBytesV1(totalBytes),floors:formatCacheBytesV1(Number(BigInt(totalBytes)-remaining))});
 let active=members.filter(member=>BigInt(member.demand)>quota.get(member.id)!);
 const share=(rows:readonly MachineShareV1[],amount:bigint,capped:boolean):void=>{
  const weight=rows.reduce((sum,row)=>sum+BigInt(row.weight),0n),parts=rows.map(row=>({row,whole:amount*BigInt(row.weight)/weight,fraction:amount*BigInt(row.weight)%weight}));
  let left=amount-parts.reduce((sum,part)=>sum+part.whole,0n);
  for(const part of [...parts].sort((first,second)=>first.fraction===second.fraction?(first.row.id<second.row.id?-1:1):(first.fraction>second.fraction?-1:1))){if(left<=0n)break;part.whole+=1n;left--;}
  for(const part of parts)quota.set(part.row.id,quota.get(part.row.id)!+(capped&&part.whole>BigInt(part.row.demand)-quota.get(part.row.id)!?BigInt(part.row.demand)-quota.get(part.row.id)!:part.whole));
 };
 while(remaining>0n&&active.length){
  const weight=active.reduce((sum,row)=>sum+BigInt(row.weight),0n),met=active.filter(row=>(BigInt(row.demand)-quota.get(row.id)!)*weight<=remaining*BigInt(row.weight));
  if(met.length){for(const row of met){remaining-=BigInt(row.demand)-quota.get(row.id)!;quota.set(row.id,BigInt(row.demand));}active=active.filter(row=>!met.includes(row));continue;}
  share(active,remaining,true);remaining=0n;active=[];
 }
 if(spare&&remaining>0n){share(members,remaining,false);remaining=0n;}
 return new Map(members.map(member=>[member.id,Number(quota.get(member.id)!)]));
}

/** 🧯️ The free bytes the host volume must keep: the declared `hostFreeFloorBytes` as the upper bound and `hostFreeFloorPercent` of the volume (aligned down, never below one alignment step) as the real one when the volume size is known, so a small volume does not demand a floor larger than its share and a large one keeps the declared bound. */
export function machineHostFloorV1(declared:Pick<MachinePolicyV1,"hostFreeFloorBytes"|"hostFreeFloorPercent"|"alignBytes">,hostTotalBytes?:number|null):number{
 if(declared.hostFreeFloorPercent===undefined||typeof hostTotalBytes!=="number"||!(hostTotalBytes>0))return declared.hostFreeFloorBytes;
 return Math.min(declared.hostFreeFloorBytes,Math.max(declared.alignBytes,Math.floor(hostTotalBytes*declared.hostFreeFloorPercent/100/declared.alignBytes)*declared.alignBytes));
}

/** 🛟️ The free bytes gc keeps on the host volume, above the hard floor: `hostReservePercent` of the volume (aligned down) bounded by the declared `hostReserveBytes`, never below `machineHostFloorV1` (the floor itself when no reserve is declared), so collection starts while a build still has room to write instead of after the volume is full. */
export function machineHostReserveV1(declared:Pick<MachinePolicyV1,"hostFreeFloorBytes"|"hostFreeFloorPercent"|"hostReserveBytes"|"hostReservePercent"|"alignBytes">,hostTotalBytes?:number|null):number{
 const floor=machineHostFloorV1(declared,hostTotalBytes);
 if(declared.hostReserveBytes===undefined)return floor;
 if(declared.hostReservePercent===undefined||typeof hostTotalBytes!=="number"||!(hostTotalBytes>0))return Math.max(floor,declared.hostReserveBytes);
 return Math.max(floor,Math.min(declared.hostReserveBytes,Math.max(declared.alignBytes,Math.floor(hostTotalBytes*declared.hostReservePercent/100/declared.alignBytes)*declared.alignBytes)));
}

/** 🧱️ The most the caches of this machine may hold in all: `hostSharePercent` of the volume (aligned down, never below one alignment step) when the volume size is known, else unbounded, so a declared total larger than the disk, as 194 GiB on a 228 GiB volume, never plans more than the volume can give. */
export function machineHostCapV1(declared:Pick<MachinePolicyV1,"hostSharePercent"|"alignBytes">,hostTotalBytes?:number|null):number{
 if(declared.hostSharePercent===undefined||typeof hostTotalBytes!=="number"||!(hostTotalBytes>0))return Infinity;
 return Math.max(declared.alignBytes,Math.floor(hostTotalBytes*declared.hostSharePercent/100/declared.alignBytes)*declared.alignBytes);
}

const demandOf=(usedBytes:number,headroomBasisPoints:number):number=>headroomBasisPoints===0?usedBytes:Number(ceilDiv(BigInt(usedBytes)*10000n,BigInt(10000-headroomBasisPoints)));
const limitOf=(quotaBytes:number,headroomBasisPoints:number):number=>Number(BigInt(quotaBytes)*BigInt(10000-headroomBasisPoints)/10000n);
const alignUp=(value:number,align:number):number=>Math.ceil(value/align)*align;
const alignDown=(value:number,align:number):number=>Math.floor(value/align)*align;

/** 🏗️ The most a store may hold of its fixed image: the image minus the room its build admission needs, the kept-free floor plus the largest reservation of one command (both declared by the headroom policy); a store without admission or without a fixed image is unbounded. */
export const machineCapacityV1=(store:Pick<MachineStoreV1,"admitsCommands">,envelopeBytes:number|null):number=>envelopeBytes===null?Infinity:Math.max(0,envelopeBytes-(store.admitsCommands?headroomReserveBytesV1(envelopeBytes):0));

/**
 * 🗺️ Plans the machine budget from what every store holds: quotas by weighted max-min fairness over the capacity each store needs for its content plus its headroom, a smaller effective total while the host is below its free-space reserve (the budget derived from the live volume: what the caches need now, each at least its floor, plus what is free minus the reserve (free space and reserve counted in content terms: scaled by the headroom the stores keep, so that evicting the planned bytes frees what the host lacks), so what the rest of the system uses counts against the caches), what each collector must free to reach the content limit of its quota, what only a holder or an owner can free (blocked) and the image size that would fit the quota.
 * A quota never exceeds the capacity of its fixed image (`machineCapacityV1`) unless its floor is larger, so the quotas of capped stores may add up to less than the total. Applying the planned evictions and planning again plans nothing further (the plan converges in one step; an excess within the tolerance is rounding, not work); a store whose demand is below its fair share is never cut.
 */
export function planMachineBudgetV1(input:Readonly<{totalBytes:number;hostFreeBytes:number|null;hostTotalBytes?:number|null;uses:readonly MachineUseV1[]}>,declared:MachinePolicyV1=machinePolicyV1()):MachinePlanV1{
 const stores=declared.stores,use=new Map(input.uses.map(row=>[row.id,row])),rows=stores.map(store=>{const held=use.get(store.id);return{store,used:held?.usedBytes??0,envelope:held?.envelopeBytes??null,allocated:held?.allocatedBytes??null,evictable:held?.evictableBytes??null};});
 const demands=rows.map(row=>demandOf(row.used,row.store.headroomBasisPoints)),floors=stores.reduce((sum,store)=>sum+store.floorBytes,0),demandTotal=demands.reduce((sum,value)=>sum+value,0); const usedTotal=rows.reduce((sum,row)=>sum+row.used,0),hostSlackOf=(slack:number):number=>usedTotal===0?slack:slack<0?-Number(ceilDiv(BigInt(-slack)*BigInt(demandTotal),BigInt(usedTotal))):Number(BigInt(slack)*BigInt(demandTotal)/BigInt(usedTotal));
 const needTotal=demands.reduce((sum,value,index)=>sum+Math.max(value,stores[index]!.floorBytes),0);
 const reserveBytes=machineHostReserveV1(declared,input.hostTotalBytes),pressureBytes=input.hostFreeBytes!==null&&input.hostFreeBytes<reserveBytes?reserveBytes-input.hostFreeBytes:0,hostBudgetBytes=input.hostFreeBytes===null?null:Math.max(0,needTotal+hostSlackOf(input.hostFreeBytes-reserveBytes)),ceilingBytes=Math.min(input.totalBytes,machineHostCapV1(declared,input.hostTotalBytes)),effectiveTotalBytes=Math.max(floors,Math.min(ceilingBytes,hostBudgetBytes??Infinity));
 const quotas=splitMachineBudgetV1(effectiveTotalBytes,rows.map((row,index)=>({id:row.store.id,weight:row.store.weightBasisPoints,floor:row.store.floorBytes,demand:demands[index]!})),true);
 const plans=rows.map((row,index):MachineStorePlanV1=>{
  const quotaBytes=Math.max(row.store.floorBytes,Math.min(quotas.get(row.store.id)!,machineCapacityV1(row.store,row.envelope))),contentLimitBytes=limitOf(quotaBytes,row.store.headroomBasisPoints),excess=Math.max(0,row.used-contentLimitBytes),excessBytes=excess>declared.toleranceBytes?excess:0,evictBytes=Math.min(excessBytes,row.evictable??row.used),blockedBytes=excessBytes-evictBytes,demandBytes=demands[index]!;
  const fit=row.envelope===null?null:quotaBytes>=demandBytes?Math.max(alignUp(demandBytes,declared.alignBytes),alignDown(quotaBytes,declared.alignBytes)):alignDown(quotaBytes,declared.alignBytes),resizeToBytes=fit!==null&&row.envelope!==null&&row.envelope-fit>=declared.alignBytes?fit:null;
  return Object.freeze({id:row.store.id,usedBytes:row.used,demandBytes,quotaBytes,contentLimitBytes,excessBytes,evictBytes,blockedBytes,envelopeBytes:row.envelope,resizeToBytes,state:blockedBytes>0?"blocked":evictBytes>0?"evict":"within"});
 });
 const usedBytes=rows.reduce((sum,row)=>sum+row.used,0),footprintBytes=rows.reduce((sum,row)=>sum+Math.max(row.allocated??row.envelope??row.used,row.used),0),evictBytes=plans.reduce((sum,plan)=>sum+plan.evictBytes,0),blockedBytes=plans.reduce((sum,plan)=>sum+plan.blockedBytes,0);
 return Object.freeze({version:1,totalBytes:input.totalBytes,effectiveTotalBytes,reserveBytes,hostBudgetBytes,pressureBytes,usedBytes,footprintBytes,overBytes:Math.max(0,footprintBytes-ceilingBytes),evictBytes,blockedBytes,converged:blockedBytes===0,stores:Object.freeze(plans)});
}

/** 🖨️ Renders a machine plan as lines in one language: the total with its source (a default total the live volume cannot give is shown as the budget derived from the volume), the host pressure, then one row per store. */
export function formatMachinePlanV1(language:CacheLanguageV1,plan:MachinePlanV1,source:MachineSourceV1):readonly string[]{
 const text=(key:string,variables:Readonly<Record<string,string|number>>={})=>cacheTextV1(language,key,variables),bytes=formatCacheBytesV1,derived=source==="default"&&plan.hostBudgetBytes!==null&&plan.hostBudgetBytes<plan.totalBytes,lines=[text("machine.title",{total:bytes(derived?Math.max(plan.hostBudgetBytes!,plan.effectiveTotalBytes):plan.totalBytes),source:text("machine.source."+(derived?"derived":source)),used:bytes(plan.usedBytes),footprint:bytes(plan.footprintBytes)})];
 if(plan.pressureBytes>0)lines.push(text("machine.pressure",{missing:bytes(plan.pressureBytes),reserve:bytes(plan.reserveBytes),effective:bytes(plan.effectiveTotalBytes)}));
 for(const row of plan.stores){
  const notes=(row.envelopeBytes!==null?text("machine.note.image",{image:bytes(row.envelopeBytes)}):"")+(row.evictBytes>0?text("machine.note.evict",{bytes:bytes(row.evictBytes)}):"")+(row.blockedBytes>0?text("machine.note.blocked",{bytes:bytes(row.blockedBytes)}):"")+(row.resizeToBytes!==null?text("machine.note.resize",{bytes:bytes(row.resizeToBytes)}):"");
  lines.push("  "+text("machine.row",{id:row.id,used:bytes(row.usedBytes),quota:bytes(row.quotaBytes),notes}));
 }
 lines.push(text(plan.overBytes>0?"machine.over":"machine.within",{over:bytes(plan.overBytes),evict:bytes(plan.evictBytes),blocked:bytes(plan.blockedBytes)}));
 return lines;
}

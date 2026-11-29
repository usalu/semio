import{mkdirSync,readFileSync,renameSync,rmSync,statSync,writeFileSync}from"node:fs";
import{dirname,join}from"node:path";
import{validateJsonSchemaSubset}from"../../../../../../../../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import{nativeImageShardCapBytesV1}from"../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🟦️.ts";
import{HOST_BUDGET_POLICY_V1,type HostBudgetActionV1,type HostBudgetPlanV1}from"./m25.ts";
import schema from"./m11.json"with{type:"json"};

const P=schema.definitions.Policy.const,texts=schema.definitions.Texts.const;
/** 📏️ The authored policy of the image unit: the declared maximum per platform and the drain file.
 * @see ./🧬️schema/🔣️.json */
export const HOST_BUDGET_IMAGE_UNIT_POLICY_V1=P;
export type HostBudgetUnmapRecordV1=Readonly<{capacityBytes:number;returns:boolean}>;
/** 🔬️ The measured records of which declared image sizes gave freed blocks back to the host while mounted (macOS, DiskImages2, 1 GiB written and deleted, sibling-volume kick). */
export const HOST_BUDGET_UNMAP_RECORDS_V1:readonly HostBudgetUnmapRecordV1[]=schema.definitions.Measurements.const.rows;

/** 🔬️ What the records bound: the largest size that returned blocks and the smallest that never did (`null` when none failed). A declared maximum is sound when it lies in `[largestReturningBytes, smallestFailingBytes)`. Pure and language-agnostic. */
export function hostBudgetUnmapBoundV1(rows:readonly HostBudgetUnmapRecordV1[]):Readonly<{largestReturningBytes:number;smallestFailingBytes:number|null}>{
 const working=rows.filter(row=>row.returns).map(row=>row.capacityBytes),failing=rows.filter(row=>!row.returns).map(row=>row.capacityBytes);
 return{largestReturningBytes:Math.max(0,...working),smallestFailingBytes:failing.length===0?null:Math.min(...failing)};
}

/** 📏️ The size of one image unit on a platform: the platform maximum of the shard protocol, lowered to the declared maximum where a measurement bounds it (macOS 32 GiB) and to the caller's own declared maximum; a purpose that needs more is sharded across images by the allocator. Linux and Windows have no bound (see `platformNotes`). */
export function hostBudgetImageUnitBytesV1(platform:string,declaredMaximumBytes:number=Infinity):number{
 const cap=nativeImageShardCapBytesV1(platform)||HOST_BUDGET_POLICY_V1.fallbackImageCapBytes,key=platform==="win32"?"windows":platform,measured=(P.maximumImageBytes as Readonly<Record<string,number>>)[key]??Infinity;
 return Math.min(cap,measured,declaredMaximumBytes);
}
/** 🗣️ The sentence that says what bounds the image unit on a platform, in both languages. */
export function hostBudgetImageUnitNoteV1(platform:string):Readonly<{en:string;de:string}>|undefined{
 return(P.platformNotes as Readonly<Record<string,{en:string;de:string}>>)[platform==="win32"?"windows":platform];
}

export type HostBudgetDrainsV1=Readonly<Record<string,number>>;
export type HostBudgetReshardImageV1=Readonly<{holders:number;linked:boolean;usedBytes:number;capacityBytes:number}>;
export type HostBudgetReshardRowV1=Readonly<{image:string;purpose:string;state:"drain"|"retire"|"gone";sinceMs:number|null}>;
export type HostBudgetReshardV1=Readonly<{actions:readonly HostBudgetActionV1[];drains:HostBudgetDrainsV1;rows:readonly HostBudgetReshardRowV1[]}>;

/** 🌊️ The online re-shard of an image above the image unit, decided from the plan's actions and a snapshot of the images: an oversize image (`retire` above `unitBytes`) that a writer holds or the checkout links into is never retired under it; its retire is taken out of the actions (so the births of its successors run at once and new units go to the new images), it is marked draining since the first time it was seen (the collectors then evict every unheld unit of it and admit none), and it is retired by the plan as soon as nothing holds it. An image that vanished loses its mark. Idempotent: the same plan with the marks of the result gives the same result. Pure and language-agnostic; the Python model beside the tests decides the same snapshots alike.
 * @see ./🧬️schema/🔣️.json */
export function hostBudgetReshardV1(input:Readonly<{actions:readonly HostBudgetActionV1[];images:Readonly<Record<string,HostBudgetReshardImageV1>>;drains:HostBudgetDrainsV1;unitBytes:number;nowMs:number}>):HostBudgetReshardV1{
 const actions:HostBudgetActionV1[]=[],drains:Record<string,number>={},rows:HostBudgetReshardRowV1[]=[];
 for(const action of input.actions){
  if(action.kind!=="retire"||action.fromBytes<=input.unitBytes){actions.push(action);continue;}
  const image=input.images[action.image];
  if(image===undefined){rows.push({image:action.image,purpose:action.purpose,state:"gone",sinceMs:null});continue;}
  const since=input.drains[action.image]??input.nowMs;
  drains[action.image]=since;
  if(image.holders>0||image.linked)rows.push({image:action.image,purpose:action.purpose,state:"drain",sinceMs:since});
  else{actions.push(action);rows.push({image:action.image,purpose:action.purpose,state:"retire",sinceMs:since});}
 }
 return{actions,drains,rows};
}
/** 🌊️ The plan with the actions of a re-shard (see `hostBudgetReshardV1`) in place of its own. */
export function hostBudgetReshardPlanV1(plan:HostBudgetPlanV1,reshard:HostBudgetReshardV1):HostBudgetPlanV1{return{...plan,actions:reshard.actions};}
/** 🪣️ Whether an image is draining: it admits no new unit and its unheld units are all victims. */
export function hostBudgetImageDrainingV1(drains:HostBudgetDrainsV1,image:string):boolean{return image in drains;}
/** 💬️ The bilingual lines of a re-shard: one per draining or retiring image, English then German. */
export function hostBudgetReshardLinesV1(rows:readonly HostBudgetReshardRowV1[],holders:Readonly<Record<string,number>>={}):readonly string[]{
 const fill=(text:string,values:Readonly<Record<string,string|number>>):string=>text.replace(/\{(\w+)\}/gu,(_,name:string)=>String(values[name]??""));
 return rows.filter(row=>row.state!=="gone").flatMap(row=>(["en","de"] as const).map(language=>fill(texts[row.state as"drain"|"retire"][language],{image:row.image,purpose:row.purpose,holders:holders[row.image]??0})));
}

/** 📍️ The file of the drain marks, beside the plan and outside every image. */
export function hostBudgetDrainFileV1(imagesDirectory:string):string{return join(imagesDirectory,...P.drainDirectory,P.drainFile);}
/** 📖️ The drain marks of an images directory; a missing, damaged, oversize or foreign file means none. */
export function readHostBudgetDrainsV1(imagesDirectory:string):HostBudgetDrainsV1{
 try{
  const file=hostBudgetDrainFileV1(imagesDirectory);
  if(statSync(file).size>P.maximumDrainBytes)return{};
  const value=JSON.parse(readFileSync(file,"utf8"));
  return validateJsonSchemaSubset(schema.definitions.Drains,value,schema).length?{}:(value as{images:Record<string,number>}).images;
 }catch{return{};}
}
/** 📝️ Publishes the drain marks atomically (temporary file, rename); an empty set removes the file. */
export function writeHostBudgetDrainsV1(imagesDirectory:string,drains:HostBudgetDrainsV1,atMs:number):void{
 const file=hostBudgetDrainFileV1(imagesDirectory),temporary=`${file}.${process.pid}.tmp`;
 if(Object.keys(drains).length===0){rmSync(file,{force:true});return;}
 mkdirSync(dirname(file),{recursive:true});
 try{writeFileSync(temporary,JSON.stringify({version:1,atMs,images:drains}));renameSync(temporary,file);}finally{rmSync(temporary,{force:true});}
}

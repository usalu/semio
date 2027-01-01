import{randomUUID}from"node:crypto";
import{readdirSync}from"node:fs";
import{join}from"node:path";
import nativeCargo from"../../../../../../🏃️process/🦀️cargo/🛤️native/🧬️schema/🔣️.json"with{type:"json"};
import{repositoryCachePartitionRootV1}from"../../../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts";
import{UNIT_CACHE_POLICY_V1}from"../../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🔏️key/🟦️.ts";
import{unitCacheRootV1}from"../../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🚪️launch/🟦️.ts";
import{claimHeldV1}from"../../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🔒️lock/🟦️.ts";
import{laneIdsV1,lanePathsV1,laneLiveV1,laneRestartHeldV1}from"../../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🟦️.ts";
import{laneHeldByBuildV1}from"../../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🛡️busy/🟦️.ts";
import{removeIdleLaneV1}from"../../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🟦️.ts";
import{carriedLaneOfV1,laneTakerV1,markCarriedLaneV1,unmarkCarriedLaneV1}from"../../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧹️idle-trim/🟦️.ts";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};

const pool=UNIT_CACHE_POLICY_V1.pool,locks=UNIT_CACHE_POLICY_V1.layout.locks,longestLine=4096;
const escaped=(text:string):string=>text.replace(/[.*+?^${}()|[\]\\]/gu,"\\$&");
const sentencesV1=(choice:string):readonly RegExp[]=>Object.values(nativeCargo.definitions.Messages.const).map(texts=>new RegExp(texts.lane.split(/(\{\w+\})/u).map(part=>part==="{lane}"?"([^\\s()]+)":part==="{choice}"?choice:/^\{\w+\}$/u.test(part)?"\\d+":escaped(part)).join(""),"gu"));
const announcements=sentencesV1(escaped(schema.announcedNew)),namings=sentencesV1("[a-z]+");
const lanesOfV1=(patterns:readonly RegExp[],text:string):readonly string[]=>[...new Set(patterns.flatMap(pattern=>[...text.matchAll(pattern)].map(match=>match[1]!)))];

/** 📣️ The ways the removal of a carried source's lane ends: the keys of the texts of the schema. */
export type CarriedLaneOutcomeV1=Readonly<{kind:keyof typeof schema.messages.en;lane?:string}>;
/** 🧾️ The outcome of every lane a job announced, in the order of the announcements (or the one outcome of a job without any), what is said about them and about the lanes of before the job, in English and German, and whether one of the lanes was left behind. */
export type CarriedLaneSaidV1=Readonly<{outcomes:readonly CarriedLaneOutcomeV1[];text:string;stays:boolean}>;

/** 📢️ The distinct lanes a text announces as new, read with the lane message of the native Cargo session in every language.
 * @see ../../../../../../🏃️process/🦀️cargo/🛤️native/🧬️schema/🔣️.json */
export function carriedLanesAnnouncedV1(text:string):readonly string[]{
 return lanesOfV1(announcements,text);
}

/** 🗣️ One outcome in English and German. */
export const carriedLaneTextV1=(outcome:CarriedLaneOutcomeV1,reason=""):string=>(["en","de"]as const).map(language=>schema.messages[language][outcome.kind].replace(/\{(lane|reason)\}/gu,(_,name:string)=>name==="lane"?outcome.lane??"":reason)).join(" / ");

/** 🪧️ One list of lanes in English and German: at most `listedLanes` names, the rest counted. */
export const carriedLanesListTextV1=(kind:keyof typeof schema.listings.en,lanes:readonly string[]):string=>{
 const more=lanes.length-schema.listedLanes,names=lanes.slice(0,schema.listedLanes).join(", ")+(more>0?" +"+more:"");
 return(["en","de"]as const).map(language=>schema.listings[language][kind].replace("{lanes}",names)).join(" / ");
};

/** 🚮️ Watches the output of one carried job and, once its processes have ended (`end`), removes every lane that this output announced as new, the way every shedding does (`removeIdleLaneV1`: its own claim, receipts first), each judged alone, so one that has to stay keeps no other. A lane goes only while it is still this job's: its record names the taker and the build that the last announcement of the job found (`laneTakerV1`, asked again under the claim of the removal) and its mark is this job's; otherwise, also when the record could not be read at the announcement, it stays and loses the mark. Nothing else is ever removed: no announcement, a foreign form or a lane that existed before the job leave every lane. Each lane is marked as this job's from its announcement on, so the maintenance of the worker takes the ones the job ended without removing (`trimWorkerLanesV1`). `end` also names the lanes of before the job that still stand and those that are gone, which this job never removes; it names neither when the lanes cannot be listed then. It acts once, never throws and says what happened to each lane; it is created before the job runs.
 * @see ./🧪️tests/🟦️.test.ts */
export function watchCarriedLaneV1(input:Readonly<{checkout:string;units?:string;note?:(line:string)=>void;now?:()=>number}>):Readonly<{push(chunk:string):void;end():CarriedLaneSaidV1}>{
 const note=input.note??((line:string)=>{process.stderr.write(line+"\n");}),now=input.now??Date.now,found=new Set<string>(),taken=new Map<string,ReturnType<typeof laneTakerV1>|null>(),job=randomUUID();
 let root:string|undefined,before:ReadonlySet<string>=new Set(),unready="",partial="",said:CarriedLaneSaidV1|undefined;
 try{root=input.units??unitCacheRootV1(repositoryCachePartitionRootV1(input.checkout,"rust"));before=new Set(laneIdsV1(root));}catch(error){unready=String((error as Error)?.message??error);}
 const pooled=(units:string,lane:string):boolean=>{try{lanePathsV1(units,lane);}catch{return false;}return!pool.reserved.includes(lane)&&!lane.startsWith(pool.product.prefix);};
 const standing=(units:string):ReadonlySet<string>|undefined=>{try{return new Set(readdirSync(join(units,UNIT_CACHE_POLICY_V1.layout.lanes)));}catch{return undefined;}};
 const read=(text:string):void=>{
  for(const lane of carriedLanesAnnouncedV1(text))found.add(lane);
  if(root===undefined)return;
  for(const lane of lanesOfV1(namings,text))if(found.has(lane)&&!before.has(lane)&&pooled(root,lane)){
   const held=taken.get(lane),taker=laneTakerV1(root,lane);
   if(held===undefined)taken.set(lane,taker??null);
   else if(held!==null&&taker?.who===held.who)taken.set(lane,taker);
   else continue;
   if(taker!==undefined)markCarriedLaneV1(root,lane,false,job);
  }
 };
 const own=(units:string,lane:string):boolean=>{const held=taken.get(lane);return held!==undefined&&held!==null&&carriedLaneOfV1(units,lane,job)&&laneTakerV1(units,lane)?.all===held.all;};
 const refusal=(units:string,id:string,conflict:boolean,custody:boolean):CarriedLaneOutcomeV1["kind"]=>{
  if(custody)return"custody";
  if(conflict)return"conflict";
  if(claimHeldV1(join(units,locks),"lane-"+id))return"claimed";
  if(laneRestartHeldV1(units,id,now()))return"held";
  const paths=lanePathsV1(units,id);
  return laneLiveV1(paths,now())?"live":laneHeldByBuildV1(paths.base)===undefined?"refused":"busy";
 };
 const remove=(units:string,lane:string):CarriedLaneOutcomeV1=>{
  if(!pooled(units,lane))return{kind:"form",lane};
  if(before.has(lane))return{kind:"older",lane};
  if(!laneIdsV1(units).includes(lane))return{kind:"gone",lane};
  const still=():boolean=>own(units,lane);
  if(!still())return{kind:"unproven",lane};
  let conflict=false,custody=false;
  if(removeIdleLaneV1(units,lane,now(),kind=>{conflict||=kind==="retentionConflict";},()=>{custody=true;},still))return{kind:"removed",lane};
  return{kind:still()?refusal(units,lane,conflict,custody):"unproven",lane};
 };
 return Object.freeze({
  push(chunk:string):void{
   const text=partial+chunk,end=text.lastIndexOf("\n")+1;
   read(text.slice(0,end));partial=text.slice(end).slice(-longestLine);
  },
  end():CarriedLaneSaidV1{
   if(said!==undefined)return said;
   const outcomes:CarriedLaneOutcomeV1[]=[],lines:string[]=[],say=(outcome:CarriedLaneOutcomeV1,reason=""):void=>{outcomes.push(Object.freeze(outcome));lines.push(carriedLaneTextV1(outcome,reason.slice(0,300)));};
   try{read(partial);}catch(error){unready=String((error as Error)?.message??error);}
   if(root===undefined)say({kind:"failed",lane:[...found].join(", ")},unready);
   else if(found.size===0)say({kind:"none"});
   else for(const lane of found)try{say(remove(root,lane));}catch(error){say({kind:"failed",lane},String((error as Error)?.message??error));}
   const left=outcomes.filter(outcome=>outcome.kind!=="removed"&&outcome.kind!=="gone");
   if(root!==undefined)for(const{kind,lane}of left)if(lane!==undefined&&taken.has(lane)&&carriedLaneOfV1(root,lane,job)){if(kind==="unproven")unmarkCarriedLaneV1(root,lane);else markCarriedLaneV1(root,lane,true,job);}
   const there=root===undefined||before.size===0?undefined:standing(root);
   if(there!==undefined)for(const[kind,stands]of[["stood",true],["vanished",false]]as const){const lanes=[...before].filter(lane=>there.has(lane)===stands);if(lanes.length>0)lines.push(carriedLanesListTextV1(kind,lanes));}
   said=Object.freeze({outcomes:Object.freeze(outcomes),text:lines.join("\n"),stays:left.length>0});
   try{note(said.text);}catch{}
   return said;
  },
 });
}

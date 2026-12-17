import {dirname,join,resolve} from "node:path";
import {cacheAreaDirectoryV1,cacheLedgerV1,type CacheTargetPlanV1} from "../../../../../💾️storage/🧾️ledger/🟦️.ts";
import {laneMessageV1} from "../../../🚪️launch/🟦️.ts";
import {converse,type NativeReclaimRunV1} from "../../🦀️native/🟦️.ts";

const GIB=1024**3,gib=(bytes:number):string=>(bytes/GIB).toFixed(1);
/** 🧮️ What a reclaim of the evictable derived areas of an image did (`reclaimed`: bytes and units removed per area) and what kept the rest (`held`: units a holder or recent use forbids to remove, per area and reason). */
export type DerivedReclaimV1=Readonly<{freedBytes:number;reclaimed:readonly Readonly<{id:string;freedBytes:number;units:number}>[];held:readonly Readonly<{id:string;reason:"held"|"quiet";bytes:number;units:number}>[]}>;
/** 🔌️ Reclaims the evictable derived areas of the image of a lane, least recently used first, for at least `demandBytes`; replaceable by tests. */
export type DerivedReclaimPortV1=(request:Readonly<{demandBytes:number;signal?:AbortSignal;progress?:(done:number,total:number)=>void;write?:(line:string)=>void}>)=>Promise<DerivedReclaimV1>;

const byId=(left:string,right:string):number=>left<right?-1:left>right?1:0;

/** 📊️ Sums the removals of the plans of the requested areas per area and groups what stayed (held by a holder or used too recently) per area and reason; plans of other areas are ignored. Pure and deterministic; an independent Python implementation agrees with it. */
export function summarizeDerivedReclaimV1(plans:readonly Pick<CacheTargetPlanV1,"id"|"removals"|"kept">[],areas:readonly string[]):DerivedReclaimV1{
 const freed=new Map<string,{freedBytes:number;units:number}>(),held=new Map<string,{id:string;reason:"held"|"quiet";bytes:number;units:number}>();
 for(const plan of plans){
  if(!areas.includes(plan.id))continue;
  for(const row of plan.removals){const area=freed.get(plan.id)??{freedBytes:0,units:0};freed.set(plan.id,{freedBytes:area.freedBytes+row.bytes,units:area.units+1});}
  for(const row of plan.kept){const key=plan.id+"\0"+row.reason,area=held.get(key)??{id:plan.id,reason:row.reason,bytes:0,units:0};held.set(key,{...area,bytes:area.bytes+row.bytes,units:area.units+1});}
 }
 const reclaimed=[...freed].sort(([left],[right])=>byId(left,right)).map(([id,area])=>({id,...area}));
 return Object.freeze({freedBytes:reclaimed.reduce((sum,area)=>sum+area.freedBytes,0),reclaimed:Object.freeze(reclaimed),held:Object.freeze([...held.values()].sort((left,right)=>byId(left.id,right.id)||byId(left.reason,right.reason)))});
}

/** 💬️ Says in `language` what a reclaim of the derived areas freed and what still holds the rest, as the sentences the refusal and the report of a lane growth carry (empty text for a reclaim that was not asked). */
export function describeDerivedReclaimV1(reclaim:DerivedReclaimV1,language:"en"|"de"):string{
 const entry=(kind:"derivedAreaEntry"|"derivedHeldEntry",row:Readonly<{id:string;units:number}>&Readonly<{freedBytes?:number;bytes?:number;reason?:"held"|"quiet"}>)=>laneMessageV1(kind,{id:row.id,gib:gib(row.freedBytes??row.bytes??0),units:row.units,reason:row.reason===undefined?"":laneMessageV1(row.reason==="held"?"derivedReasonHeld":"derivedReasonQuiet",{},language)},language);
 const head=reclaim.reclaimed.length>0?laneMessageV1("derivedReclaimed",{freedGib:gib(reclaim.freedBytes),areas:reclaim.reclaimed.map(row=>entry("derivedAreaEntry",row)).join(", ")},language):laneMessageV1("derivedNothing",{},language);
 return head+(reclaim.held.length>0?laneMessageV1("derivedHeld",{held:reclaim.held.map(row=>entry("derivedHeldEntry",row)).join("; ")},language):"");
}

/** 🎯️ The evictable derived areas the ledger declares for the unit cache root `root`: those of the rust partition whose collection says `admission: "evict"`, when `root` is the `u` directory of `image` (the Rust image of the workspace); a store of any other image is never collected through the ledger of the workspace. */
export function derivedAreaIdsV1(root:string,image:string,ledger=cacheLedgerV1()):readonly string[]{
 if(resolve(dirname(root))!==resolve(image)||root.slice(dirname(root).length+1)!=="u")return Object.freeze([]);
 return Object.freeze(ledger.areas.filter(area=>area.partition==="rust"&&area.collect?.admission==="evict").map(area=>area.id).sort(byId));
}

/** 🏠️ The Rust image of a workspace: the mount of the declared `rust` partition directory. */
export function derivedImageRootV1(workspace:string,ledger=cacheLedgerV1()):string|null{
 const area=ledger.areas.find(row=>row.id==="rust"),directory=area===undefined?null:cacheAreaDirectoryV1(workspace,ledger,area);
 return directory===null?null:join(directory,"m");
}

/** ♻️ The reclaim port of the unit cache root `root` that collects its declared evictable derived areas through `repo cache gc --area=<ids> --reclaim=<bytes> --json` (the ledger collector: least recently used units first, never a held or recently used one, progress and cancellation included); a root outside the Rust image of the workspace reclaims nothing; with `dryRun` it only plans (`--dry-run`) and the summary says what it would remove. A failing collection throws; an aborted `signal` rethrows as an abort.
 * @see ../../../../../../💾️storage/🧾️ledger/🟦️.ts */
export function derivedReclaimPortV1(root:string,options:Readonly<{workspace?:string;run?:NativeReclaimRunV1;dryRun?:boolean}>={}):DerivedReclaimPortV1{
 return async request=>{
  request.signal?.throwIfAborted();
  const workspace=options.workspace??process.cwd(),image=derivedImageRootV1(workspace),areas=image===null?[]:derivedAreaIdsV1(root,image);
  if(areas.length===0)return summarizeDerivedReclaimV1([],[]);
  const lines:string[]=[],args=["cache","gc","--area="+areas.join(","),"--reclaim="+Math.max(1,Math.floor(request.demandBytes)),"--json","--language=en",...options.dryRun===true?["--dry-run"]:[]];
  const finished=await(options.run??converse)({directory:workspace,args,signal:request.signal,onOutput:line=>{lines.push(line);},onReport:line=>{const step=/^\[script\] cache:[^:]+:(\d+)\/(\d+)$/u.exec(line);if(step)request.progress?.(Number(step[1]),Number(step[2]));else request.write?.(line);}});
  request.signal?.throwIfAborted();
  if(finished.code===130)throw new DOMException("reclaim cancelled","AbortError");
  if(finished.code!==0)throw Error("repo cache gc exited with "+finished.code);
  const result=JSON.parse(lines.join("\n")) as {plans:readonly Pick<CacheTargetPlanV1,"id"|"removals"|"kept">[]};
  return summarizeDerivedReclaimV1(result.plans,areas);
 };
}

import type {CasPolicyV1} from "../🧬️schema/🟦️.ts";
import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";

/** ✂️ Where the least-recently-accessed entries stop being kept: everything older than `access` goes, and of the entries accessed exactly then, in scan order, as many as `tieBytes` still needs. `access` is Infinity when even all candidates cannot cover the need. */
export type CasCutV1=Readonly<{access:number;tieBytes:number}>;
/** 🏷️ Why an entry is evicted: its age, its area cap or the host cap. */
export type CasReasonV1="age"|"area"|"host";
/** 📐️ The declared bounds of one area: its own byte cap and idle age (null is unbounded). */
export type CasAreaBoundsV1=Readonly<{capBytes:number|null;maxAgeMs:number|null}>;
/** 📐️ What one planner needs: the policy, the bounds per area id (the area `store` is the host store), bytes held by tool-owned images, the clock, and the bytes the partition that holds the store is above its low watermark (`partitionNeedBytes`, 0 when it is not above its high watermark or unknown); `unreferencedStepBytes` bounds that cut to this many bytes, oldest first (a continuous sweep frees in small steps); `unreferencedOnly` makes the host cut take every candidate (the objects nothing references and no grace protects) and nothing else; `incremental` makes a collection above the high watermark of the cap free only `incrementBytes` below that watermark instead of everything down to the low one, so that collection runs continuously in small steps. */
export type CasPlannerConfigV1=Readonly<{policy:Pick<CasPolicyV1,"capBytes"|"highWatermark"|"lowWatermark">&Partial<Pick<CasPolicyV1,"incrementBytes"|"heldCapBytes">>;incremental?:boolean;areas:readonly (CasAreaBoundsV1&Readonly<{id:string}>)[];externalBytes:number;nowMs:number;partitionNeedBytes?:number;unreferencedOnly?:boolean;unreferencedStepBytes?:number}>;
/** 📊️ The planner's totals after the first pass; `shortfallBytes` is what the candidates could not free of the larger need, split into what is still missing against the store's own cap (`capShortfallBytes`, the only part that may ever evict a held entry) and against the partition (`partitionShortfallBytes`, pressure from every consumer of the disk, never the store's to settle with held entries). */
export type CasPlanTotalsV1=Readonly<{totalBytes:number;protectedBytes:number;candidateBytes:number;plannedBytes:number;keptBytes:number;shortfallBytes:number;capShortfallBytes:number;partitionShortfallBytes:number;needBytes:number}>;
/** 🔎️ The evaluator of the second pass; call `decide` for every entry in the same scan order as `add`. */
export type CasEvaluatorV1=Readonly<{decide(area:string,access:number,size:number,expired?:boolean):CasReasonV1|null}>;
/** 🧮️ A streaming planner: `add` every entry in scan order (first pass), `finish` for totals and the evaluator. */
export type CasPlannerV1=Readonly<{add(area:string,access:number,size:number,protectedEntry:boolean,expired?:boolean):void;finish():Readonly<{totals:CasPlanTotalsV1;evaluator():CasEvaluatorV1}>}>;

class Columns{
 access=new Float64Array(1024);size=new Float64Array(1024);area=new Uint16Array(1024);expired=new Uint8Array(1024);n=0;
 push(area:number,access:number,size:number,expired:boolean):void{
  if(this.n===this.access.length){const grow=this.n*2;for(const key of ["access","size"] as const){const next=new Float64Array(grow);next.set(this[key]);this[key]=next;}const next=new Uint16Array(grow);next.set(this.area);this.area=next;const flags=new Uint8Array(grow);flags.set(this.expired);this.expired=flags;}
  this.expired[this.n]=expired?1:0;this.access[this.n]=access;this.size[this.n]=size;this.area[this.n]=area;this.n++;
 }
}

/** ✂️ The cut over `indices` (scan order) that frees at least `need` bytes oldest-first; null when `need` is not positive. */
export function casCutV1(access:Float64Array,size:Float64Array,indices:Uint32Array,need:number):CasCutV1|null{
 if(!(need>0))return null;
 const order=Uint32Array.from(indices).sort((left,right)=>access[left]!-access[right]!||left-right);let sum=0;
 for(const index of order){
  if(sum+size[index]!>=need){
   const at=access[index]!;let below=0;
   for(const other of order){if(access[other]!>=at)break;below+=size[other]!;}
   return{access:at,tieBytes:need-below};
  }
  sum+=size[index]!;
 }
 return{access:Infinity,tieBytes:0};
}

class Rule{
 private left:number;
 private readonly cut:CasCutV1;
 constructor(cut:CasCutV1){this.cut=cut;this.left=cut.tieBytes;}
 test(access:number,size:number):boolean{
  if(access<this.cut.access)return true;
  if(access===this.cut.access&&this.left>0){this.left-=size;return true;}
  return false;
 }
}

/** 🧮️ Creates the streaming least-recently-accessed planner. Stage 1 drops entries idle longer than their area's age and the transient inputs whose lease ended (`expired`); stage 2 cuts an area above its cap down to the low watermark share; stage 3 cuts the host total above the high watermark down to the low watermark, and the bytes the partition is above its low watermark (less what stages 1 and 2 already free), whichever needs more, oldest first across all areas, never touching protected entries (pinned, leased, linked or too young), which count toward every total. Memory is 20 bytes per candidate entry, no strings. */
export function createCasPlannerV1(config:CasPlannerConfigV1):CasPlannerV1{
 const ids=config.areas.map(area=>area.id),index=new Map(ids.map((id,position)=>[id,position])),columns=new Columns(),areaProtected=new Float64Array(ids.length);let protectedBytes=0;
 const {capBytes,highWatermark,lowWatermark}=config.policy;
 return Object.freeze({
  add(area,access,size,protectedEntry,expired=false){
   const position=index.get(area);if(position===undefined)throw refuseBuildV1("invalid","cas.declared-cache-area-required",{area:String(area)});
   if(protectedEntry){protectedBytes+=size;areaProtected[position]!+=size;}else columns.push(position,access,size,expired);
  },
  finish(){
   const {n,access,size,area,expired}=columns,live=new Uint8Array(n).fill(1);let reasonsAge=0;
   const ageBefore=config.areas.map(row=>row.maxAgeMs===null?-Infinity:config.nowMs-row.maxAgeMs);
   for(let i=0;i<n;i++)if(expired[i]||access[i]!<ageBefore[area[i]!]!){live[i]=0;reasonsAge+=size[i]!;}
   const areaRules:(CasCutV1|null)[]=[];let planned=reasonsAge;
   for(let a=0;a<ids.length;a++){
    const cap=config.areas[a]!.capBytes;let bytes=areaProtected[a]!;const members:number[]=[];
    for(let i=0;i<n;i++)if(area[i]===a&&live[i]){bytes+=size[i]!;members.push(i);}
    const cut=cap!==null&&bytes>cap?casCutV1(access,size,Uint32Array.from(members),bytes-cap*lowWatermark):null;areaRules.push(cut);
    if(cut){const rule=new Rule(cut);for(const i of members)if(rule.test(access[i]!,size[i]!)){live[i]=0;planned+=size[i]!;}}
   }
   let after=config.externalBytes+protectedBytes;const survivors:number[]=[];
   for(let i=0;i<n;i++)if(live[i]){after+=size[i]!;survivors.push(i);}
   const capNeed=after>capBytes*highWatermark?(config.incremental?Math.min(after-capBytes*lowWatermark,after-capBytes*highWatermark+(config.policy.incrementBytes??Infinity)):after-capBytes*lowWatermark):0,partitionNeed=Math.max(0,(config.partitionNeedBytes??0)-planned),need=config.unreferencedOnly?(config.unreferencedStepBytes??Infinity):Math.max(capNeed,partitionNeed),hostCut=casCutV1(access,size,Uint32Array.from(survivors),need);
   const heldCap=config.policy.heldCapBytes??capBytes,heldNeed=heldCap===capBytes?capNeed:after>heldCap*highWatermark?(config.incremental?Math.min(after-heldCap*lowWatermark,after-heldCap*highWatermark+(config.policy.incrementBytes??Infinity)):after-heldCap*lowWatermark):0;
   let hostBytes=0,short=0,capShort=0,partitionShort=0;
   if(hostCut){const rule=new Rule(hostCut);for(const i of survivors)if(rule.test(access[i]!,size[i]!))hostBytes+=size[i]!;if(!config.unreferencedOnly){short=Math.max(0,need-hostBytes);capShort=Math.max(0,heldNeed-hostBytes);partitionShort=Math.max(0,partitionNeed-hostBytes);}}
   let candidate=0;for(let i=0;i<n;i++)candidate+=size[i]!;
   const total=config.externalBytes+protectedBytes+candidate,removed=planned+hostBytes;
   return{
    totals:Object.freeze({totalBytes:total,protectedBytes,candidateBytes:candidate,plannedBytes:removed,keptBytes:total-removed,shortfallBytes:short,capShortfallBytes:capShort,partitionShortfallBytes:partitionShort,needBytes:config.unreferencedOnly?hostBytes:need}),
    evaluator():CasEvaluatorV1{
     const rules=areaRules.map(cut=>cut?new Rule(cut):null),host=hostCut?new Rule(hostCut):null;
     return{decide(areaId,at,bytes,gone=false){
      const position=index.get(areaId)!;
      if(gone||at<ageBefore[position]!)return "age";
      if(rules[position]?.test(at,bytes))return "area";
      if(host?.test(at,bytes))return "host";
      return null;
     }};
    },
   };
  },
 });
}

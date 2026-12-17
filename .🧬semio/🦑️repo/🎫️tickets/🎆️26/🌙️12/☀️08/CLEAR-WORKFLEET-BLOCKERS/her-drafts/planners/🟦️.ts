/** 🧮️ DRAFT (not in the live tree): the HER pure planners of TRIAGE #8 items 3 to 5 and the disk arbiter, checked against ./vectors.json and ./oracle.py.
 * @see ./vectors.json */
export const rcguOrphansV1=(files:readonly string[],laneRustcRunning:boolean):readonly string[]=>laneRustcRunning?[]:files.filter(name=>name.endsWith(".rcgu.o")&&name.length>".rcgu.o".length);

export type SealDecisionV1=Readonly<{action:"evict"|"keep";reason:"unfinished"|"already-shared"|"sealed-first"|"seal-failed"|"emergency-unsealed-loss"}>;
export const sealDecisionV1=(unit:Readonly<{finished:boolean;sharedHas:boolean;seal:"ok"|"failed"|"n/a";emergency:boolean}>):SealDecisionV1=>
 !unit.finished?{action:"evict",reason:"unfinished"}:unit.sharedHas?{action:"evict",reason:"already-shared"}:unit.seal==="ok"?{action:"evict",reason:"sealed-first"}:unit.emergency?{action:"evict",reason:"emergency-unsealed-loss"}:{action:"keep",reason:"seal-failed"};

export type ArbiterCandidateV1=Readonly<{path:string;collector:string;class:"temporary"|"sealed"|"image";bytes:number;rebuildCostMs:number;lastUseMs:number;claimed:boolean}>;
export type ArbiterFactsV1=Readonly<{hostFreeBytes:number;floorBytes:number;reserves:Readonly<Record<string,number>>;candidates:readonly ArbiterCandidateV1[]}>;
export type ArbiterPlanV1=Readonly<{status:"ok"|"plan"|"blocked";plan:readonly string[];missingBytes:number}>;
const rank={temporary:0,sealed:1,image:2} as const;
/** 🧭️ Orders by class, then rebuild cost per byte (cross-multiplied in BigInt), then older use, then path; claimed candidates never appear. */
export function arbiterPlanV1(facts:ArbiterFactsV1):ArbiterPlanV1{
 const need=facts.floorBytes+Object.values(facts.reserves).reduce((a,b)=>a+b,0)-facts.hostFreeBytes;
 if(need<=0)return{status:"ok",plan:[],missingBytes:0};
 const order=facts.candidates.filter(row=>!row.claimed).sort((a,b)=>{
  if(a.class!==b.class)return rank[a.class]-rank[b.class];
  const left=BigInt(a.rebuildCostMs)*BigInt(b.bytes),right=BigInt(b.rebuildCostMs)*BigInt(a.bytes);
  if(left!==right)return left<right?-1:1;
  return a.lastUseMs!==b.lastUseMs?a.lastUseMs-b.lastUseMs:a.path<b.path?-1:a.path>b.path?1:0;
 });
 let got=0;const plan:string[]=[];
 for(const row of order){if(got>=need)break;plan.push(row.path);got+=row.bytes;}
 return got>=need?{status:"plan",plan,missingBytes:0}:{status:"blocked",plan:[],missingBytes:need-got};
}

export const IMAGE_INITIAL_BYTES_V1=67108864;
export type ImageFindingV1=Readonly<{finding:null|"storage.image-below-need"|"storage.image-need-unknown";shortBytes?:number;hostBytesNeeded?:number;hostShort?:boolean}>;
/** 📏️ The exact bytes a below-minimum image is short and what the host must have free to grow it; a mounted or detached image is judged alike and an undeclared need is itself a finding. */
export function imageMinimumV1(image:Readonly<{imageBytes:number;needBytes:number|null;hostFreeBytes:number}>):ImageFindingV1{
 if(image.needBytes===null)return{finding:"storage.image-need-unknown"};
 const shortBytes=Math.max(0,image.needBytes-image.imageBytes);
 if(shortBytes===0)return{finding:null};
 const hostBytesNeeded=Math.max(0,image.needBytes+IMAGE_INITIAL_BYTES_V1-image.imageBytes);
 return{finding:"storage.image-below-need",shortBytes,hostBytesNeeded,hostShort:image.hostFreeBytes<hostBytesNeeded};
}

import {readFileSync,readdirSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {UNIT_CACHE_POLICY_V1} from "../../../🔏️key/🟦️.ts";
import {laneLiveV1,lanePathsV1,measureLaneSizeV1} from "../../../🧵️lane/🟦️.ts";

const rules=UNIT_CACHE_POLICY_V1.growth,idPattern=/^[a-z0-9]{1,12}$/u;
/** 🧾️ What a lane promised to grow to: the size `expectedBytes` the admission projected for it and the moment `atMs` it claimed, which orders the claims of concurrent lanes. */
export type LaneGrowthClaimV1=Readonly<{expectedBytes:number;atMs:number}>;
const claimPath=(root:string,lane:string):string=>join(lanePathsV1(root,lane).base,rules.reservationFile);

/** 🧾️ Writes the claim of a lane next to its metadata (a file of its own, atomically replaced), so lanes admitted at the same moment see each other before any of them wrote a byte. */
export function claimLaneGrowthV1(root:string,lane:string,claim:LaneGrowthClaimV1):void{
 const path=claimPath(root,lane),stage=path+"."+process.pid;writeFileSync(stage,JSON.stringify(claim));renameSync(stage,path);
}

/** 🧾️ Gives the claim of a lane back: its compile ended or was never admitted. */
export function releaseLaneGrowthV1(root:string,lane:string):void{rmSync(claimPath(root,lane),{force:true});}

/** 🧾️ The claim of a lane, `undefined` when it has none or the file is unreadable. */
export function readLaneGrowthClaimV1(root:string,lane:string):LaneGrowthClaimV1|undefined{
 try{const row=JSON.parse(readFileSync(claimPath(root,lane),"utf8"));return Number.isSafeInteger(row?.expectedBytes)&&Number.isSafeInteger(row?.atMs)?{expectedBytes:row.expectedBytes,atMs:row.atMs}:undefined;}catch{return undefined;}
}

/** 🚦️ The bytes the lanes ahead of `lane` still have to grow by: every other live lane whose claim is older (ties broken by lane id) counts its expected size minus what it holds now. A claim of a dead lane counts nothing, so a crashed compile never blocks the queue. */
export function outstandingLaneGrowthV1(root:string,lane:string,options:Readonly<{nowMs?:number;live?:typeof laneLiveV1;measure?:(root:string,lane:string)=>number}>={}):Readonly<{bytes:number;lanes:number}>{
 const nowMs=options.nowMs??Date.now(),live=options.live??laneLiveV1,measure=options.measure??((r:string,l:string)=>measureLaneSizeV1(r,l).bytes),mine=readLaneGrowthClaimV1(root,lane);
 let ids:string[];try{ids=readdirSync(join(root,UNIT_CACHE_POLICY_V1.layout.lanes)).filter(name=>idPattern.test(name)&&name!==lane);}catch{return Object.freeze({bytes:0,lanes:0});}
 let bytes=0,lanes=0;
 for(const id of ids){
  const claim=readLaneGrowthClaimV1(root,id);if(claim===undefined||mine!==undefined&&(claim.atMs>mine.atMs||claim.atMs===mine.atMs&&id>lane))continue;
  if(!live(lanePathsV1(root,id),nowMs))continue;
  const remaining=Math.max(0,claim.expectedBytes-measure(root,id));if(remaining>0){bytes+=remaining;lanes++;}
 }
 return Object.freeze({bytes,lanes});
}

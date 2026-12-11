import {createHash} from "node:crypto";
import {mkdirSync,readFileSync,readdirSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {hostCapacityDirectoryV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts";
import {ownProcessIdentityV1,parseProcessIdentityV1} from "../../../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import {processAliveV1,tryClaimV1,type ClaimV1} from "../../🔒️lock/🟦️.ts";
import {UNIT_CACHE_POLICY_V1} from "../../🔏️key/🟦️.ts";

const rules=UNIT_CACHE_POLICY_V1.growth.reservation;
/** 📐️ The authored policy of the growth reservations. */
export const GROWTH_RESERVATION_POLICY_V1=rules;
/** 🎟️ One reservation as the pure rules see it: the image and lane that hold it, the bytes, whether the growth draws on the host volume and when it was made. */
export type GrowthReservationV1=Readonly<{image:string;lane:string;bytes:number;hostBound:boolean;atMs:number}>;

/** ⏳️ The bytes of a reservation that its lane is still expected to write: they shrink linearly to nothing over the ramp, as the lane's own files show up in the free space. Exact integer arithmetic. */
export function outstandingGrowthBytesV1(row:Pick<GrowthReservationV1,"bytes"|"atMs">,nowMs:number,rampMilliseconds:number=rules.rampMilliseconds):number{
 const left=Math.max(0,Math.min(rampMilliseconds,rampMilliseconds-(nowMs-row.atMs)));
 return Number(BigInt(row.bytes)*BigInt(left)/BigInt(rampMilliseconds));
}

/** 🧮️ What the reservations of the peers of a lane hold: every other lane of the same image, and every lane of another image when both growths draw on the host volume. Pure and deterministic; `peers` counts the rows that still hold bytes. */
export function reservedByPeersV1(input:Readonly<{rows:readonly GrowthReservationV1[];image:string;lane:string;hostBound:boolean;nowMs:number}>,rampMilliseconds:number=rules.rampMilliseconds):Readonly<{reservedBytes:number;peers:number}>{
 let reservedBytes=0,peers=0;
 for(const row of input.rows){
  if(row.image===input.image&&row.lane===input.lane)continue;
  if(row.image!==input.image&&!(row.hostBound&&input.hostBound))continue;
  const held=outstandingGrowthBytesV1(row,input.nowMs,rampMilliseconds);
  if(held>0){reservedBytes+=held;peers++;}
 }
 return Object.freeze({reservedBytes,peers});
}

/** 📂️ The host-wide ledger directory of the reservations. */
export function growthReservationDirectoryV1(environment:Readonly<Record<string,string|undefined>>=process.env):string{return join(hostCapacityDirectoryV1(environment),rules.directory);}
const fileOf=(directory:string,image:string,lane:string):string=>join(directory,createHash("sha256").update(image).digest("hex").slice(0,12)+"-"+lane+".json");

/** 📖️ Reads the live reservations of the ledger; a row whose process is gone, that is older than the abandonment bound or that is unreadable is removed. */
export function readGrowthReservationsV1(directory:string,nowMs:number=Date.now()):readonly GrowthReservationV1[]{
 let names:string[];try{names=readdirSync(directory).filter(name=>name.endsWith(".json")).slice(0,rules.maximumRows);}catch{return[];}
 const rows:GrowthReservationV1[]=[];
 for(const name of names){
  const path=join(directory,name);
  try{
   const row=JSON.parse(readFileSync(path,"utf8")),owner=parseProcessIdentityV1(row?.owner);
   if(row?.version!==1||owner===undefined||typeof row.image!=="string"||typeof row.lane!=="string"||!Number.isSafeInteger(row.bytes)||row.bytes<1||!Number.isSafeInteger(row.atMs)||typeof row.hostBound!=="boolean")throw Error("invalid");
   if(nowMs-row.atMs>=rules.abandonedMilliseconds||!processAliveV1(owner)){rmSync(path,{force:true});continue;}
   rows.push(Object.freeze({image:row.image,lane:row.lane,bytes:row.bytes,hostBound:row.hostBound,atMs:row.atMs}));
  }catch{try{rmSync(path,{force:true});}catch{}}
 }
 return Object.freeze(rows);
}

/** 🖊️ Writes the reservation of one lane (atomically; one row per image and lane). */
export function writeGrowthReservationV1(directory:string,row:GrowthReservationV1):void{
 mkdirSync(directory,{recursive:true});
 const path=fileOf(directory,row.image,row.lane),temporary=path+"."+process.pid+".tmp",owner=ownProcessIdentityV1();
 writeFileSync(temporary,JSON.stringify({version:1,image:row.image,lane:row.lane,bytes:row.bytes,hostBound:row.hostBound,atMs:row.atMs,owner:{pid:owner.pid,startMs:owner.startMs}}));
 renameSync(temporary,path);
}

/** 🔓️ Ends the reservation of one lane; never throws. */
export function releaseGrowthReservationV1(directory:string,image:string,lane:string):void{try{rmSync(fileOf(directory,image,lane),{force:true});}catch{}}

/** 🔐️ Takes the cross-process claim under which the ledger is read, decided on and written; `undefined` after the declared attempts. */
export async function claimGrowthLedgerV1(directory:string,sleep:(milliseconds:number)=>Promise<void>):Promise<ClaimV1|undefined>{
 for(let attempt=0;attempt<rules.claimAttempts;attempt++){
  const claim=tryClaimV1(directory,rules.claim);if(claim!==undefined)return claim;
  await sleep(rules.claimPollMilliseconds);
 }
 return undefined;
}

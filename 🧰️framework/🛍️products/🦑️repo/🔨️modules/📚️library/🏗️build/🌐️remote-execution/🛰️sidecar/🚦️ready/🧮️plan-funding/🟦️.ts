import{readFileSync,readdirSync}from"node:fs";
import{join}from"node:path";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};

/** 🧮️ The declared policy of the plan funding.
 * @see ./🧬️schema/🔣️.json */
export const PLAN_FUNDING_POLICY_V1=Object.freeze(schema.definitions.Policy.const);

export type PlanRefusalKindV1="unfundable"|"nested"|"grew";
export type PlanRefusalV1=Readonly<{kind:PlanRefusalKindV1;needMegabytes:number;brokerMegabytes:number}>;
export type PlanPeerV1=Readonly<{origin:string;ceilingMegabytes:number;ready:boolean;ageMilliseconds:number}>;
export type PlanFundingActionV1="grant-wait"|"fleet-wait"|"fleet-unfundable";
export type PlanFundingV1=Readonly<{action:PlanFundingActionV1;code:"plan-grant-wait"|"plan-fleet-wait"|"plan-fleet-unfundable";waitMilliseconds:number;neededMegabytes:number;ceilingMegabytes:number;bestMegabytes:number;candidates:readonly string[]}>;

/** 🔭️ The memory refusal a stage tail carries: a slice load measured above the most the host capacity broker can give, a nested graph plan that outgrew the grant of the command around it, or a load that grew past its grant; `null` when the lines say none of them. */
export function readyPlanRefusalV1(lines:readonly string[]):PlanRefusalV1|null{
 const P=PLAN_FUNDING_POLICY_V1.patterns,plain=lines.map(line=>line.replace(/\u001b\[[0-9;]*m/gu,""));
 for(const line of plain){
  const lean=new RegExp(P.unfundable,"u").exec(line);
  if(lean!==null)return{kind:"unfundable",needMegabytes:Number(lean[1]),brokerMegabytes:Number(lean[2])};
 }
 for(const line of plain){
  const nested=new RegExp(P.nested,"u").exec(line);
  if(nested!==null)return{kind:"nested",needMegabytes:Number(nested[1]),brokerMegabytes:Number(nested[3])};
 }
 return plain.some(line=>new RegExp(P.grew,"u").test(line))?{kind:"grew",needMegabytes:0,brokerMegabytes:0}:null;
}

/** 📏️ The most one graph plan can ever be granted on a machine of `totalMegabytes`: the ceiling of the slice pool. */
export function planCeilingMegabytesV1(totalMegabytes:number):number{
 const P=PLAN_FUNDING_POLICY_V1;
 return totalMegabytes>0?Math.min(P.maximumMegabytes,Math.floor(totalMegabytes*P.hostCapBasisPoints/10000)):0;
}

/** 🧭️ What a worker does with a plan it cannot fund: wait for memory when its own ceiling could carry the grant, wait for a plan of a peer that can carry it, or say that no machine of the fleet can. Never raises a ceiling; a stale or own peer row never counts.
 * @see ./🧪️tests/🟦️.ts */
export function readyPlanFundingV1(input:Readonly<{refusal:PlanRefusalV1;ceilingMegabytes:number;self:string;peers:readonly PlanPeerV1[]}>):PlanFundingV1{
 const P=PLAN_FUNDING_POLICY_V1,{refusal,ceilingMegabytes}=input,needed=refusal.kind==="grew"?0:refusal.kind==="nested"?refusal.needMegabytes:Math.ceil(refusal.needMegabytes*10000/P.overGrantBasisPoints);
 const fresh=input.peers.filter(peer=>peer.origin!==input.self&&peer.ageMilliseconds<=P.peerFreshMilliseconds),best=Math.max(ceilingMegabytes,...fresh.map(peer=>peer.ceilingMegabytes));
 const result=(action:PlanFundingActionV1,waitMilliseconds:number,candidates:readonly string[]=[]):PlanFundingV1=>Object.freeze({action,code:P.codes[action] as PlanFundingV1["code"],waitMilliseconds,neededMegabytes:needed,ceilingMegabytes,bestMegabytes:best,candidates});
 if(needed<=ceilingMegabytes)return result("grant-wait",refusal.kind==="nested"?P.nestedWaitMilliseconds:P.grantWaitMilliseconds);
 const able=fresh.filter(peer=>peer.ceilingMegabytes>=needed).sort((first,second)=>Number(second.ready)-Number(first.ready)||second.ceilingMegabytes-first.ceilingMegabytes||(first.origin<second.origin?-1:first.origin>second.origin?1:0));
 return able.length>0?result("fleet-wait",P.fleetWaitMilliseconds,able.slice(0,P.candidatesMaximum).map(peer=>peer.origin)):result("fleet-unfundable",P.fleetUnfundableMilliseconds);
}

/** 🗣️ The line a failed plan stage adds to its tail: the need, the own and the best ceiling and the peers that could fund it, in English and German. */
export function readyPlanFundingLineV1(funding:PlanFundingV1):string{
 const texts=schema.definitions.Texts.const,line=(language:"en"|"de")=>texts[language].line.replace("{needed}",String(funding.neededMegabytes)).replace("{ceiling}",String(funding.ceilingMegabytes)).replace("{best}",String(funding.bestMegabytes)).replace("{action}",funding.action).replace("{candidates}",funding.candidates.length===0?texts[language].none:texts[language].of.replace("{names}",funding.candidates.join(", ")));
 return`${line("en")} / ${line("de")}`;
}

/** 👥️ The peers of the group store: every origin with a `memory.json` (its physical memory gives the ceiling) and its `ready.json` (ready or not, and how long ago it beat). A row that cannot be read is no peer. */
export function readPlanPeersV1(input:Readonly<{store:string;now:number;list?:(directory:string)=>readonly string[];read?:(file:string)=>string}>):readonly PlanPeerV1[]{
 const P=PLAN_FUNDING_POLICY_V1,list=input.list??(directory=>readdirSync(directory)),read=input.read??(file=>readFileSync(file,"utf8")),base=join(input.store,"v1","origins"),rows:PlanPeerV1[]=[];
 let origins:readonly string[]=[];
 try{origins=list(base);}catch{return rows;}
 for(const origin of origins){
  try{
   const memory=JSON.parse(read(join(base,origin,P.memoryName))) as {host?:{totalMegabytes?:unknown}},status=JSON.parse(read(join(base,origin,P.statusName))) as {ready?:unknown;updatedMs?:unknown},total=Number(memory.host?.totalMegabytes),updated=Number(status.updatedMs);
   if(!(total>0)||!Number.isFinite(updated))continue;
   rows.push({origin,ceilingMegabytes:planCeilingMegabytesV1(total),ready:status.ready===true,ageMilliseconds:Math.max(0,input.now-updated)});
  }catch{}
 }
 return rows;
}

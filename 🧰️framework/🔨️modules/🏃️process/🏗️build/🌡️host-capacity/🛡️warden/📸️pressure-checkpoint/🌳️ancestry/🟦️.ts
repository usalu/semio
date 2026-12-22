import schema from "../../🧬️schema/🔣️.json" with {type:"json"};

export type PressureCensusRowV2=Readonly<{pid:number;parent:number;elapsedSeconds:number;start:string;birthEpochMs?:number;residentKilobytes?:number}>;
type Member=Readonly<{row:PressureCensusRowV2;start:string;birthMs:number;exact:boolean}>;
const policy=schema.definitions.PressureCheckpointPolicy.const;

/** 🌳️ Builds bounded process ancestry from sampled, birth-verified process identities. */
export function createPressureCensusV2(rows:readonly PressureCensusRowV2[],atMs:number,startedAtMs=atMs):Readonly<{entries:ReadonlyMap<number,PressureCensusRowV2|undefined>;lineage(pid:number,expectedStart?:string):Readonly<{members:readonly Member[];unverified:boolean}>}>|undefined{
 if(!Array.isArray(rows)||rows.length===0||rows.length>policy.maximumCensusRows||!Number.isSafeInteger(atMs)||atMs<0||!Number.isSafeInteger(startedAtMs)||startedAtMs<0||startedAtMs>atMs)return;
 const entries=new Map<number,PressureCensusRowV2|undefined>();
 for(const row of rows){if(!row||!Number.isSafeInteger(row.pid)||row.pid<0)return;if(row.pid===0)continue;entries.set(row.pid,entries.has(row.pid)?undefined:row);}
 const member=(row:PressureCensusRowV2):Member|undefined=>{
  if(!Number.isSafeInteger(row.parent)||row.parent<0||typeof row.start!=="string")return;
  if(row.birthEpochMs!==undefined){const birthMs=row.birthEpochMs;if(!Number.isSafeInteger(birthMs)||birthMs<0||birthMs>atMs)return;return{row,start:new Date(birthMs).toISOString(),birthMs,exact:true};}
  if(!row.start||!Number.isSafeInteger(row.elapsedSeconds)||row.elapsedSeconds<0)return;const birthMs=Date.parse(row.start),elapsed=row.elapsedSeconds*1000;if(!Number.isSafeInteger(birthMs)||birthMs>atMs||birthMs<startedAtMs-elapsed-2000||birthMs>atMs-elapsed+1000)return;return{row,start:row.start,birthMs,exact:false};
 };
 return{entries,lineage(pid,expectedStart){const members:Member[]=[],seen=new Set<number>();let next=pid,previous:Member|undefined;for(let depth=0;depth<=policy.maximumAncestorDepth;depth++){
  if(!Number.isSafeInteger(next)||next<=0||seen.has(next))return{members,unverified:true};seen.add(next);const row=entries.get(next),current=row&&member(row);if(!current||depth===0&&expectedStart!==undefined&&current.start!==expectedStart&&!(current.exact&&expectedStart===""))return{members,unverified:true};
  if(previous&&(current.birthMs>previous.birthMs||current.exact&&previous.exact&&current.birthMs===previous.birthMs))return{members,unverified:true};members.push(current);if(row.parent<=1)return{members,unverified:false};previous=current;next=row.parent;
 }return{members,unverified:true};}};
}

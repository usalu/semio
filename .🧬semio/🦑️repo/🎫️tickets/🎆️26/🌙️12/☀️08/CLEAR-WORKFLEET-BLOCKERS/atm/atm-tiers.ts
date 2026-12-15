/** 🧬️ ATM draft of the TypeScript twin, to be placed into `🎣️tiers/🟦️.ts` (schema `BaseGuardCase`, `SetVerdictCase`, `SetPlanCase`, `SetPolicy`) once FLIGHT 84 has a VIEW READY line. Written and checked against atm-vectors.json only. */
export const SET_POLICY_V1=Object.freeze({waitSeconds:60,abandonSeconds:300,horizonSeconds:900,minMembers:2,maxMembers:256,maxBytes:64*1024*1024});

export type BaseGuardVerdictV1="same"|"apply"|"set-back"|"diverged"|"stale-base"|"local-deleted";

/** 🛡️ The verdict on one inbound put, link or delete against the content on this machine (content ids: sha-256 of the bytes, `null` absent). `relation` is the lineage order of the applied version to the base of the entry. */
export function baseGuardVerdictV1(local:string|null,applied:string|null,base:string|null,incoming:string|null,relation:"same"|"behind"|"ahead",published:boolean,staleTree:boolean):BaseGuardVerdictV1{
 if(local===incoming)return "same";
 if(local===null&&applied===null)return "apply";
 if(local===null)return staleTree?"set-back":"local-deleted";
 if(local===applied)return relation==="ahead"?"stale-base":"apply";
 if(local===base||published)return "apply";
 return staleTree?"set-back":"diverged";
}

export type SetVerdictV1="release"|"conflict"|"wait"|"escalate"|"abandon"|"veto"|"apply";

/** 🧳️ What a receiver does with the members of one change set (`missing + ready + conflicts + superseded + foreign = size`). */
export function setVerdictV1(row:Readonly<{size:number;missing:number;conflicts:number;superseded:number;foreign:number;ageSeconds:number;hlcAgeSeconds:number;vetoed:boolean}>,policy=SET_POLICY_V1):SetVerdictV1{
 if(row.size-row.superseded-row.foreign<=0||row.hlcAgeSeconds>policy.horizonSeconds)return "release";
 if(row.conflicts>0)return "conflict";
 if(row.missing>0)return row.ageSeconds>=policy.abandonSeconds?"abandon":row.ageSeconds>=policy.waitSeconds?"escalate":"wait";
 return row.vetoed?"veto":"apply";
}

/** 📦️ The publisher's grouping of one quiet window into change sets: members in path order, split at `maxMembers` and `maxBytes`; `.git/` and `.cache/` paths, files above `maxBytes` and chunks below `minMembers` stay unmarked. */
export function setPlanV1(files:readonly Readonly<{path:string;bytes:number}>[],policy=SET_POLICY_V1):Readonly<{sets:string[][];unmarked:string[]}>{
 const odd:string[]=[],members=files.filter(file=>file.path.startsWith(".git/")||file.path.startsWith(".cache/")||file.bytes>policy.maxBytes?(odd.push(file.path),false):true).sort((left,right)=>left.path<right.path?-1:1);
 const chunks:Array<Array<{path:string;bytes:number}>>=[[]];let used=0;
 for(const file of members){
  const last=chunks[chunks.length-1]!;
  if(last.length>0&&(last.length===policy.maxMembers||used+file.bytes>policy.maxBytes)){chunks.push([]);used=0;}
  chunks[chunks.length-1]!.push(file);used+=file.bytes;
 }
 const sets=chunks.filter(chunk=>chunk.length>=policy.minMembers).map(chunk=>chunk.map(file=>file.path));
 return {sets,unmarked:[...odd,...chunks.filter(chunk=>chunk.length<policy.minMembers).flat().map(file=>file.path)].sort()};
}

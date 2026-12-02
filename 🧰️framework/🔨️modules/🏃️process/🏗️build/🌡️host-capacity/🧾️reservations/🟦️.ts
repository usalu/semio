import schema from"./🧬️schema/🔣️.json"with{type:"json"};

/** 🧾️ The declared release reasons. */
export const RESERVATION_RELEASES_V1=Object.freeze([...schema.definitions.Release.enum]);
/** 🪪️ The identity of the root of an owned process tree: a pid alone is reused, so pid, start time and boot together. */
export type TreeIdentityV1=Readonly<{pid:number;startMs:number;bootId:string}>;
/** 🎫️ One grant held for a tree. */
export type TreeGrantV1=Readonly<{id:string;owner:TreeIdentityV1;kind:"explicit"|"synthetic";phase:string;megabytes:number;sinceMs:number;ended:boolean}>;
/** 🚪️ A grant that stopped counting and why. */
export type GrantReleaseV1=Readonly<{id:string;reason:"stale-boot"|"owner-dead"|"phase-ended"|"superseded"}>;
/** 🧮️ The one reservation of a tree: the grant that stands and the ones it replaced. */
export type TreeReservationV1=Readonly<{key:string;megabytes:number;grantId:string;kind:"explicit"|"synthetic";phase:string}>;
/** 🎯️ The reconciliation: one reservation per live tree, the total, and every released grant with its reason. */
export type ReconciledV1=Readonly<{reservations:readonly TreeReservationV1[];totalMegabytes:number;released:readonly GrantReleaseV1[]}>;

/** 🔑️ The key of a tree identity. */
export const treeKeyV1=(owner:TreeIdentityV1):string=>`${owner.pid}:${owner.startMs}:${owner.bootId}`;

/** 🧾️ Reconciles all grants of a host into ONE effective reservation per owned process tree. A grant of another boot, of a dead owner (`alive` holds the keys of live trees) or of an ended phase is released; of the remaining grants of one tree the explicit ones win over synthetic ones, then the newest `sinceMs`, then the larger megabytes, then the smaller id; the others are released as superseded. Two owners that share a pid but not the start are two trees. A pure function every language ports as written.
 * @see ./🧪️tests/🐍️oracle/🐍️.py */
export function reconcileReservationsV1(grants:readonly TreeGrantV1[],bootId:string,alive:ReadonlySet<string>):ReconciledV1{
 const released:GrantReleaseV1[]=[],byTree=new Map<string,TreeGrantV1[]>();
 for(const grant of grants){
  const key=treeKeyV1(grant.owner);
  if(grant.owner.bootId!==bootId)released.push({id:grant.id,reason:"stale-boot"});
  else if(!alive.has(key))released.push({id:grant.id,reason:"owner-dead"});
  else if(grant.ended)released.push({id:grant.id,reason:"phase-ended"});
  else byTree.set(key,[...(byTree.get(key)??[]),grant]);
 }
 const rank=(grant:TreeGrantV1):readonly[number,number,number]=>[grant.kind==="explicit"?1:0,grant.sinceMs,grant.megabytes];
 const better=(left:TreeGrantV1,right:TreeGrantV1):boolean=>{
  const a=rank(left),b=rank(right);
  for(let index=0;index<3;index++)if(a[index]!==b[index])return a[index]!>b[index]!;
  return left.id<right.id;
 };
 const reservations:TreeReservationV1[]=[];
 for(const [key,list] of byTree){
  const winner=list.reduce((best,grant)=>better(grant,best)?grant:best);
  for(const grant of list)if(grant!==winner)released.push({id:grant.id,reason:"superseded"});
  reservations.push({key,megabytes:winner.megabytes,grantId:winner.id,kind:winner.kind,phase:winner.phase});
 }
 reservations.sort((a,b)=>a.key<b.key?-1:a.key>b.key?1:0);
 released.sort((a,b)=>a.id<b.id?-1:a.id>b.id?1:0);
 return Object.freeze({reservations,totalMegabytes:reservations.reduce((sum,row)=>sum+row.megabytes,0),released});
}

/** 🏁️ Ends one phase of a tree: its grants are marked ended, so the next reconciliation releases them and the tree keeps the reservation of the phase that follows. */
export const endPhaseV1=(grants:readonly TreeGrantV1[],owner:TreeIdentityV1,phase:string):readonly TreeGrantV1[]=>grants.map(grant=>treeKeyV1(grant.owner)===treeKeyV1(owner)&&grant.phase===phase?{...grant,ended:true}:grant);

import {foldNameV1} from "../../🚧️boundary/🟦️.ts";

/** 🧩️ One live non-directory entry of the folded manifest, as the structural conflict rule sees it. */
export type ClashEntryV1=Readonly<{path:string;hlc:string}>;

/** 🔑️ The fleet-wide comparison key of a path: the fold of the boundary, so that paths which collide on the most restrictive file system share it. */
export const clashKeyV1=(path:string):string=>foldNameV1(path);

/** ⚔️ Tells whether two live entries cannot coexist on the most restrictive file system: their keys are equal (case collision) or the key of one is a directory prefix of the other (a file or link with entries below it). Equal paths are the same entry and never clash. */
export function clashV1(left:string,right:string):boolean{
 if(left===right)return false;
 const one=clashKeyV1(left),two=clashKeyV1(right);
 return one===two||two.startsWith(`${one}/`)||one.startsWith(`${two}/`);
}

/** 🥇️ Tells whether `left` ranks above `right` when both clash: a composed (NFC) spelling always ranks above a decomposed one, because NFC is the canonical form of a name; otherwise the newer hlc ranks higher. */
export function outranksV1(left:ClashEntryV1,right:ClashEntryV1):boolean{
 const composed=left.path===left.path.normalize("NFC");
 return composed!==(right.path===right.path.normalize("NFC"))?composed:left.hlc>right.hlc;
}

/** 🏆️ The structural conflict rule as a pure function of the live entries: entries are taken newest hlc first and an entry is kept unless it clashes with one that was kept already; the result maps every retired path to the kept path that retired it. The rule reads nothing but the entries, so every machine that folds the same manifest retires the same paths. */
export function retiredV1(entries:readonly ClashEntryV1[]):ReadonlyMap<string,string>{
 const order=[...entries].sort((left,right)=>outranksV1(left,right)?-1:outranksV1(right,left)?1:left.path<right.path?-1:1),kept=new Map<string,string>(),below=new Map<string,string>(),retired=new Map<string,string>();
 for(const {path} of order){
  const key=clashKeyV1(path);
  let winner=kept.get(key)??below.get(key);
  for(let cut=key.lastIndexOf("/");winner===undefined&&cut>0;cut=key.lastIndexOf("/",cut-1))winner=kept.get(key.slice(0,cut));
  if(winner!==undefined){retired.set(path,winner);continue;}
  kept.set(key,path);
  for(let cut=key.lastIndexOf("/");cut>0;cut=key.lastIndexOf("/",cut-1)){const parent=key.slice(0,cut);if(!below.has(parent))below.set(parent,path);}
 }
 return retired;
}

/** 📜️ One content event of one path as the stale rule sees it: its hlc, the content it leaves (`sha256`, `null` for a delete) and the content the sender's own register held when it wrote it (`base`); `reassert` marks an explicit republish or restore of the sender. */
export type ContentEventV1=Readonly<{hlc:string;sha256:string|null;base:string|null;reassert?:true}>;

/** 🧓 The stale-republish rule as a pure function of the events of one path: the event with `hlc` is a republish of old content, not an edit, when it leaves content, differs from its predecessor (the event with the greatest smaller hlc), was not written on top of that predecessor (`base` differs from the predecessor's content) and leaves content that an earlier event had left already. The answer is the content of the predecessor, which the fleet keeps. The rule reads nothing but the events, so every machine that holds the same events decides alike; an event whose predecessor is unknown is never stale. */
export function staleRepublishV1(events:readonly ContentEventV1[],hlc:string):Readonly<{winner:string|null}>|undefined{
 const order=[...events].sort((left,right)=>left.hlc<right.hlc?-1:left.hlc>right.hlc?1:0),index=order.findIndex(event=>event.hlc===hlc);
 if(index<=0)return undefined;
 const event=order[index]!,predecessor=order[index-1]!;
 if(event.sha256===null||event.sha256===predecessor.sha256||event.base===predecessor.sha256)return undefined;
 return order.slice(0,index-1).some(older=>older.sha256===event.sha256)?{winner:predecessor.sha256}:undefined;
}

/** 🧱️ How many admitted contents of a path the admission rule remembers (newest first); a base older than that is foreign. */
export const ADMISSION_CHAIN_V1=16;

/** 🪪️ One content event of one path as the admission rule sees it: `operation`, the content it leaves (`null` for a delete), the content its author read (`base`, `null` for a create) and the republish marker: a reassert is a daemon echo, never an author act, so it is refused with `echo` while the head has content; over a deleted or absent head it is the restore marker and is admitted when its base is the head. */
export type AdmissionEventV1=Readonly<{hlc:string;operation:"put"|"delete";sha256:string|null;base:string|null;reassert?:true}>;

/** 🚦️ What the admission rule decides for one event: `admitted` (written on the head, changes it), `noop` (leaves the content the head has, whatever its base), `echo` (a reassert that would change the head), `stale-base` (written on an older admitted content), `foreign-base` (written on content outside the chain) or `no-base` (a blind write over live content). */
export type AdmissionVerdictV1="admitted"|"noop"|"echo"|"stale-base"|"foreign-base"|"no-base";

/** 📒️ The decisions over the events of one path with the head and the chain they leave (newest first, the head first when it has content). */
export type AdmissionV1=Readonly<{verdicts:readonly Readonly<{hlc:string;verdict:AdmissionVerdictV1}>[];head:string|null;chain:readonly string[]}>;

/** 🤝️ Compare-and-swap by ancestry as a pure function of the events of one path in hlc order (twin of `admit` in `../⚙️engine/🧬️lineage/🦀️.rs` and of the oracle `🧪️tests/🐍️.py`): an event is admitted when its `base` is the head, refused when it was written on an older content (`stale-base`), on content outside the last 16 (`foreign-base`) or on nothing over live content (`no-base`); an event that leaves the content the head already has changes nothing. A refused event stays in the journal and never moves the head; every machine that holds the same events decides alike, in any listing order.
 * @see ./🧪️tests/🧫️fixtures/🔣️.json `admission` */
export function admitV1(events:readonly AdmissionEventV1[]):AdmissionV1{
 const order=[...events].sort((left,right)=>left.hlc<right.hlc?-1:left.hlc>right.hlc?1:0),verdicts:{hlc:string;verdict:AdmissionVerdictV1}[]=[];
 let head:string|null=null,chain:string[]=[];
 for(const event of order){
  const content=event.operation==="put"?event.sha256:null;
  let verdict:AdmissionVerdictV1;
  if(content===head)verdict="noop";
  else if(event.reassert===true&&head!==null)verdict="echo";
  else if(event.base===head){verdict="admitted";head=content;if(content!==null)chain=[content,...chain.filter(item=>item!==content)].slice(0,ADMISSION_CHAIN_V1);}
  else if(event.base===null)verdict="no-base";
  else if(chain.includes(event.base))verdict="stale-base";
  else verdict="foreign-base";
  verdicts.push({hlc:event.hlc,verdict});
 }
 return {verdicts,head,chain};
}

import {SEVERITY_WEIGHT,STATUSES,PRIORITIES,type Blocker} from "../📐️model/🟦️.ts";
import {byBytes,jaccard,tokens} from "../🔑️fingerprint/🟦️.ts";
import {gate,judge,problems,type Event,type Problem,type Warning} from "../🛡️replay/🟦️.ts";

const HALF_LIFE_MS=72*3_600_000,FLEET_FACTOR=1.5,SIMILARITY=0.5;
export type LogRecord={origin:string;sequence:number;kind:string;data:unknown};
export type Folded={rows:Blocker[];warnings:Warning[]};
type Lookup=(id:string)=>Blocker|undefined;

const push=(list:string[],value:string):void=>{if(!list.includes(value))list.push(value);};
const roundHalfAway=(value:number):number=>Math.sign(value)*Math.round(Math.abs(value));

/** 🎯️ The score of a row at a moment: severity x occurrences x origins x scope x decay, rounded to six decimals. */
export function score(row:Blocker,now:number):number{
 const scope=row.suggestion.scope==="fleet"?FLEET_FACTOR:1,age=Math.max(0,now-row.lastAt);
 const value=SEVERITY_WEIGHT[row.severity]!*(1+row.confirmations)*Math.max(row.origins.length,1)*scope*Math.pow(0.5,age/HALF_LIFE_MS);
 return roundHalfAway(value*1e6)/1e6;
}

/** 🔗️ The row a duplicate chain ends in: follows `duplicateOf` while a row is a duplicate and its target exists, stops before it would revisit a row. */
export function canonical(find:Lookup,row:Blocker):Blocker{
 const seen=[row.id];let current=row;
 while(current.status==="duplicate"){
  const next=current.duplicateOf===undefined?undefined:find(current.duplicateOf);
  if(next===undefined||seen.includes(next.id))break;
  seen.push(next.id);current=next;
 }
 return current;
}

/** 🔄️ Whether making `current` a duplicate of `target` closes a cycle: the chain from `target` reaches `current` (or `target` is `current`). */
export function closesCycle(find:Lookup,current:string,target:string):boolean{
 const seen=[target];let id=target;
 for(;;){
  if(id===current)return true;
  const row=find(id),next=row!==undefined&&row.status==="duplicate"?row.duplicateOf:undefined;
  if(next===undefined||seen.includes(next))return false;
  seen.push(next);id=next;
 }
}

const kindOf=(event:Event):string=>`blocker.${event.kind}`;
const order=(left:Event&{origin:string;sequence:number},right:Event&{origin:string;sequence:number}):number=>
 Number(left.kind!=="report")-Number(right.kind!=="report")||left.data.at-right.data.at||byBytes(left.origin,right.origin)||left.sequence-right.sequence;

/** 🧺️ Adds the own history of every duplicate (1 + its confirmations, reporters, origins, last seen) to the row its duplicate chain ends in; the duplicate keeps its own counts. Every share comes from the own counts before the roll-up, so a chain counts each row once. */
function rollUp(rows:Map<string,Blocker>):void{
 const find:Lookup=id=>rows.get(id),shares=[...rows.values()].filter(row=>row.status==="duplicate").flatMap(row=>{
  const target=canonical(find,row);
  return target.id===row.id||target.status==="duplicate"?[]:[{target:target.id,occurrences:1+row.confirmations,reporters:[...row.reporters],origins:[...row.origins],lastAt:row.lastAt}];
 });
 for(const share of shares){
  const row=rows.get(share.target)!;
  row.confirmations+=share.occurrences;share.reporters.forEach(value=>push(row.reporters,value));share.origins.forEach(value=>push(row.origins,value));row.lastAt=Math.max(row.lastAt,share.lastAt);
 }
}

/** 🧬️ Folds the events of every origin into unranked rows scored at `now`. Every line passes the replay gate; a failing line is skipped and warned about. Reports apply first, so a reaction from a machine whose clock runs behind still finds its row, then by time, origin and sequence. */
export function fold(records:readonly LogRecord[],now:number):Folded{
 const warnings:Warning[]=[],events:(Event&{origin:string;sequence:number})[]=[];
 for(const record of records){
  const judged=judge(()=>gate(record.origin,record.sequence,record.kind,record.data));
  if(judged.ok)events.push({...judged.value,origin:record.origin,sequence:record.sequence});
  else warnings.push({origin:record.origin,sequence:record.sequence,kind:record.kind,problem:judged.problem});
 }
 events.sort(order);
 const rows=new Map<string,Blocker>(),find:Lookup=id=>rows.get(id);
 for(const event of events){
  const {origin,sequence}=event,skipped=(problem:Problem):void=>{warnings.push({origin,sequence,kind:kindOf(event),problem});};
  if(event.kind==="report"){
   const data=event.data,id=`${origin}-${sequence}`;
   if(!rows.has(id))rows.set(id,{id,status:"open",summary:data.summary,...data.detail===undefined?{}:{detail:data.detail},category:data.category,severity:data.severity,...data.area===undefined?{}:{area:data.area},suggestion:data.suggestion,evidence:data.evidence,...data.ticket===undefined?{}:{ticket:data.ticket},...data.goal===undefined?{}:{goal:data.goal},fingerprint:data.fingerprint,reporters:[data.agent],origins:[data.origin],confirmations:0,firstAt:data.at,lastAt:data.at,score:0});
  }else if(event.kind==="confirm"){
   const data=event.data,row=rows.get(data.blocker);
   if(row===undefined)skipped(problems.unknownBlocker(data.blocker));
   else if(row.status!=="resolved"){row.confirmations+=1;push(row.reporters,data.agent);push(row.origins,data.origin);row.lastAt=Math.max(row.lastAt,data.at);}
  }else if(event.kind==="triage"){
   const data=event.data,row=rows.get(data.blocker);
   if(row?.status==="resolved")continue;
   const target=data.duplicateOf,refusal=row===undefined?problems.unknownBlocker(data.blocker):target===undefined?undefined:!rows.has(target)?problems.unknownBlocker(target):closesCycle(find,data.blocker,target)?problems.duplicateCycle(target):undefined;
   if(refusal!==undefined)skipped(refusal);
   else if(row!==undefined){
    row.status=data.decision;row.decision=data.decision;
    for(const [key,value] of [["priority",data.priority],["duplicateOf",data.duplicateOf],["triageTicket",data.ticket]] as const){if(value===undefined)delete row[key];else row[key]=value;}
   }
  }else{
   const data=event.data,row=rows.get(data.blocker);
   if(row===undefined)skipped(problems.unknownBlocker(data.blocker));
   else if(row.status!=="resolved"){row.status="resolved";row.resolution=data.resolution;}
  }
 }
 rollUp(rows);
 const folded=[...rows.keys()].sort(byBytes).map(id=>rows.get(id)!);
 folded.forEach(row=>{row.score=score(row,now);});
 warnings.sort((left,right)=>byBytes(left.origin,right.origin)||left.sequence-right.sequence);
 return {rows:folded,warnings};
}

const priorityOf=(row:Blocker):number=>row.priority===undefined?Number.MAX_SAFE_INTEGER:PRIORITIES.indexOf(row.priority);
const compare=(row:Blocker,other:Blocker):number=>STATUSES.indexOf(row.status)-STATUSES.indexOf(other.status)||priorityOf(row)-priorityOf(other)||other.score-row.score||byBytes(row.id,other.id);

/** 🏅️ Ranks rows: status order, then priority (untriaged last), then score descending, then id. */
export const rank=(rows:readonly Blocker[]):Blocker[]=>[...rows].sort(compare);

/** ⏳️ Whether a blocker still takes confirmations: neither resolved nor a duplicate. */
export const unresolved=(row:Blocker):boolean=>row.status!=="resolved"&&row.status!=="duplicate";

/** 👯️ The ranked unresolved rows whose summary shares at least half its tokens with `summary`, at most `limit`, `skip` excluded. */
export function similar(rows:readonly Blocker[],summary:string,skip:string|undefined,limit:number):Blocker[]{
 const wanted=tokens(summary);
 return rows.filter(row=>unresolved(row)&&row.id!==skip).map(row=>({similarity:jaccard(wanted,tokens(row.summary)),row})).filter(item=>item.similarity>=SIMILARITY)
  .sort((left,right)=>right.similarity-left.similarity||compare(left.row,right.row)).slice(0,limit).map(item=>item.row);
}

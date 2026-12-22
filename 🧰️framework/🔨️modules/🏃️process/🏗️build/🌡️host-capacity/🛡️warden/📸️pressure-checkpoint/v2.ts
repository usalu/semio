import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import type {HostWardenDecisionV1,HostWardenGrantV1,HostWardenHostV1,HostWardenSubjectV1} from "../🟦️.ts";
const policy=schema.definitions.PressureCheckpointPolicy.const;
type Row=Readonly<{pid:number;parent:number;start:string;elapsedSeconds:number;birthEpochMs?:number;residentKilobytes?:number}>;
export type PressureInputV2=Readonly<{atMs:number;startedAtMs?:number;host:HostWardenHostV1;decision:Pick<HostWardenDecisionV1,"level"|"trigger"|"hold">;subjects:readonly HostWardenSubjectV1[];grants:readonly HostWardenGrantV1[];rows:readonly Row[]}>;
const name=(value:string|undefined)=>value&&/^[A-Za-z0-9._-]{1,64}$/u.test(value)?value:null;
function birth(row:Row):number|undefined{if(Number.isSafeInteger(row.birthEpochMs)&&row.birthEpochMs!>0)return row.birthEpochMs;const parsed=Date.parse(row.start);return Number.isFinite(parsed)&&parsed>=0?parsed:undefined;}
function start(row:Row):string|null{return row.birthEpochMs!==undefined&&birth(row)!>0?new Date(row.birthEpochMs).toISOString():row.start?row.start.slice(0,64):null;}
function same(row:Row,ms:number|undefined):boolean{const b=birth(row);return b!==undefined&&ms!==undefined&&(row.birthEpochMs!==undefined?b===ms:Math.floor(b/1000)===Math.floor(ms/1000));}
/** 📸️ Builds a bounded census and birth-verified grant associations from one sampled process table. */
export function pressureCheckpointV2(input:PressureInputV2,code:string){
 const counts=new Map<number,number>(),byPid=new Map<number,Row>();for(const row of input.rows.length<=policy.maximumCensusRows?input.rows:[]){if(row.pid<=0)continue;counts.set(row.pid,(counts.get(row.pid)??0)+1);byPid.set(row.pid,row);}
 const unique=(pid:number)=>counts.get(pid)===1?byPid.get(pid):undefined;
 const grantsAll=[...input.grants].sort((a,b)=>b.reservedMegabytes-a.reservedMegabytes||a.pid-b.pid||(a.id<b.id?-1:a.id>b.id?1:0));
 const grants=grantsAll.slice(0,policy.maximumRows).map(g=>({id:name(g.id),parentId:name(g.parentId),pid:g.pid,startMs:g.startMs??null,observedStart:(()=>{const r=unique(g.pid);return r&&same(r,g.startMs)?start(r):null;})(),reservedMegabytes:g.reservedMegabytes}));
 const matching=(row:Row)=>grantsAll.filter(g=>g.pid===row.pid&&same(row,g.startMs));
 const subjects=[...input.subjects].sort((a,b)=>b.megabytes-a.megabytes||a.pid-b.pid).slice(0,policy.maximumRows).map(subject=>{
  const first=unique(subject.pid);let current=first,depth=0,unverified=!first||!start(first)||!!subject.start&&subject.start!==first.start;const matches:{id:string;depth:number}[]=[],seen=new Set<number>();
  while(current&&!unverified){const b=birth(current);if(b===undefined||b>input.atMs||seen.has(current.pid)){unverified=true;break}seen.add(current.pid);for(const g of matching(current))matches.push({id:g.id,depth});if(current.parent<=1)break;const parent=unique(current.parent);if(!parent||birth(parent)===undefined||birth(parent)!>=b||depth>=policy.maximumAncestorDepth){unverified=true;break}current=parent;depth++;}
  const links:{grant:number;depth:number}[]=[];let omitted=0;for(const match of matches){const index=grants.findIndex(g=>g.id===match.id);if(index<0||links.length>=policy.maximumLinks)omitted++;else links.push({grant:index,depth:match.depth});}
  return {pid:subject.pid,start:first&&start(first)||subject.start?.slice(0,64)||null,kind:subject.kind.slice(0,32),scope:subject.scope??"process",megabytes:subject.megabytes,residentMegabytes:subject.residentMegabytes??null,ownership:{links,omitted,unverified}};
 });
 type Category={processes:number;missingResident:number;residentKilobytes:number|null;overflow:boolean};
 const category=():Category=>({processes:0,missingResident:0,residentKilobytes:0,overflow:false});
 let memory:{managed:Category;unmanaged:Category;unknown:Category}|null=null;
 if(input.rows.length>0&&input.rows.length<=policy.maximumCensusRows){
  memory={managed:category(),unmanaged:category(),unknown:category()};const subjectRoots=new Map(input.subjects.map(s=>[s.pid,s]));
  for(const [pid,row] of byPid){let current:Row|undefined=row,kind:"managed"|"unmanaged"|"unknown"="unknown",depth=0;const seen=new Set<number>();
   while(current){const b=birth(current);if(counts.get(current.pid)!==1||b===undefined||b>input.atMs||seen.has(current.pid)||depth>policy.maximumAncestorDepth)break;seen.add(current.pid);
    const subject=subjectRoots.get(current.pid),owners=input.grants.filter(g=>g.pid===current!.pid);if(subject&&(!subject.start||subject.start===current.start)||owners.some(g=>same(current!,g.startMs))){kind="managed";break}if(owners.length)break;
    if(current.parent===0){kind="unmanaged";break}const parent=unique(current.parent);if(!parent||birth(parent)===undefined||birth(parent)!>=b)break;current=parent;depth++;
   }
   const target=memory[kind];target.processes++;const rss=counts.get(pid)===1?row.residentKilobytes:undefined;if(!Number.isSafeInteger(rss)||rss!<0){target.missingResident++;continue}if(!target.overflow){const total=(target.residentKilobytes??0)+rss!;if(!Number.isSafeInteger(total)){target.residentKilobytes=null;target.overflow=true}else target.residentKilobytes=total;}
  }
  for(const value of Object.values(memory))if(value.processes>0&&value.processes===value.missingResident)value.residentKilobytes=null;
 }
 const result={version:2 as const,atMs:input.atMs,...input.startedAtMs!==undefined&&Number.isSafeInteger(input.startedAtMs)&&input.startedAtMs>0&&input.startedAtMs<=input.atMs?{startedAtMs:input.startedAtMs}:{},code,level:input.decision.level,trigger:input.decision.trigger,hold:input.decision.hold,host:input.host,memory,subjects,omittedSubjects:input.subjects.length-subjects.length,grants,omittedGrants:input.grants.length-grants.length};
 while(Buffer.byteLength(JSON.stringify(result))>policy.maximumBytes&&(subjects.length||grants.length)){
  if(subjects.length>=grants.length){subjects.pop();result.omittedSubjects++;}else{const index=grants.length-1;grants.pop();result.omittedGrants++;for(const subject of subjects){const links=subject.ownership.links;for(let i=links.length-1;i>=0;i--)if(links[i]!.grant===index){links.splice(i,1);subject.ownership.omitted++;}}}
 }
 if(Buffer.byteLength(JSON.stringify(result))>policy.maximumBytes)throw Error("pressure checkpoint exceeds byte budget");return result;
}

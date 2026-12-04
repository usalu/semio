import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {REPO_PROFILE_PHASE_PATTERN_V1} from "../🟨️.mjs";
const limits=schema.definitions.CapturePolicy.const;

export type ProfilePhaseV1=Readonly<{id:number;depth:number;phase:string;start:number;duration:number}>;
export type ProfileProcessV1=Readonly<{pid:number;timeOrigin:number;rows:readonly ProfilePhaseV1[]}>;

function row(value:Partial<ProfilePhaseV1>|null):value is ProfilePhaseV1{
 return value!==null&&Number.isInteger(value.id)&&Number.isInteger(value.depth)&&typeof value.phase==="string"&&Number.isFinite(value.start)&&Number.isFinite(value.duration);
}

/** 📖️ Reads phase-profile lines embedded in owned child stderr. */
export function profileProcessLinesV1(text:string):readonly ProfileProcessV1[]{
 const result:ProfileProcessV1[]=[];
 for(const raw of text.split("\n")){
  const line=raw.trim();
  if(!line.startsWith("{")||!line.endsWith("}"))continue;
  try{
   const value=JSON.parse(line);
   if(value.version===1&&value.unit==="ms"&&Number.isInteger(value.pid)&&value.pid>0&&Number.isFinite(value.timeOrigin)
    &&Array.isArray(value.rows)&&value.rows.length<=limits.maximumRows&&value.rows.every(row))result.push(value);
  }catch{}
 }
 return result;
}

/** ⚖️ Allocates each covered instant once, with later processes and nested phases owning their respective intervals. */
export function projectPhaseTimeV1(processes:readonly ProfileProcessV1[],wall:number,isEvent:(phase:string)=>boolean){
 const ordered=[...processes].sort((a,b)=>a.timeOrigin-b.timeOrigin||a.pid-b.pid),anchor=ordered[0]?.timeOrigin??0;
 const pids=new Set<number>(),sources=new Map<string,number>(),seen=new Set<string>(),events:string[]=[];
 type Interval={rank:number;depth:number;id:number;phase:string};
 const edges:{time:number;interval:Interval;begin:boolean}[]=[];
 for(const process of ordered){
  pids.add(process.pid);
  const source=process.pid+":"+process.timeOrigin;
  const rank=sources.get(source)??sources.size;
  sources.set(source,rank);
  for(const row of process.rows){
   const key=rank+":"+row.id;
   if(seen.has(key)||row.phase.length>limits.maximumPhase||!REPO_PROFILE_PHASE_PATTERN_V1.test(row.phase))continue;
   seen.add(key);events.push(row.phase);
   const from=process.timeOrigin-anchor+row.start,to=Math.min(wall,from+row.duration),start=Math.max(0,from);
   if(isEvent(row.phase)||to<=start)continue;
   const interval={rank,depth:row.depth,id:row.id,phase:row.phase};
   edges.push({time:start,interval,begin:true},{time:to,interval,begin:false});
  }
 }
 edges.sort((a,b)=>a.time-b.time||Number(a.begin)-Number(b.begin));
 const active=new Set<Interval>(),phases=new Map<string,number>();
 const preferred=(a:Interval,b:Interval)=>a.rank>b.rank||a.rank===b.rank&&(a.depth>b.depth||a.depth===b.depth&&a.id>b.id);
 let covered=0,previous=0;
 for(const edge of edges){
  let owner:Interval|undefined;
  for(const row of active)if(owner===undefined||preferred(row,owner))owner=row;
  if(owner!==undefined){
   const duration=edge.time-previous;
   phases.set(owner.phase,(phases.get(owner.phase)??0)+duration);covered+=duration;
  }
  if(edge.begin)active.add(edge.interval);else active.delete(edge.interval);
  previous=edge.time;
 }
 return {processes:pids.size,phases,events,uncovered:Math.max(0,wall-covered)};
}

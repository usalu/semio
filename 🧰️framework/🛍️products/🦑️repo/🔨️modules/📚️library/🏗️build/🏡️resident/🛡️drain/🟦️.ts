import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🛡️ The pure decisions of the drain rule: a promotion only moves the pointer, a run keeps the generation it started on, a superseded service ends only without a client and a plan in flight, a run ends only its own process tree, a younger generation never ends a busy predecessor, and an explicit `stop` is the only signal to a service.
 * @see ./🧬️schema/🔣️.json the records and the EN/DE texts, ./🧪️tests/🧫️fixtures/🔣️.json the vectors shared with the Rust twin, ../🏠️machine-daemon/🟦️.ts `planDaemonHandoverV1` */
export type DrainGenerationV1=string;
export type DrainServiceV1=Readonly<{generation:DrainGenerationV1;clients:number;inFlight:number;stalledMs:number}>;
export type DrainVerdictV1=Readonly<{generation:DrainGenerationV1;action:"retain"|"drain"|"stop";reason:"wanted"|"clients"|"in-flight"|"unused";stuck:boolean}>;
export type DrainProcessV1=Readonly<{pid:number;ppid:number;owner:string|null;kind:"run"|"service"|"tool"}>;
export type DrainKillScopeV1=Readonly<{pids:readonly number[];unknown:boolean}>;
export type DrainRetentionV1=Readonly<{keep:readonly Readonly<{digest:string;reason:"current"|"run"|"client"|"previous"|"young"}>[];remove:readonly string[]}>;
export const DRAIN_POLICY_V1=schema.definitions.Policy.const;
export const DRAIN_TEXTS_V1=schema.definitions.Texts.const;

const byText=(left:string,right:string):number=>left<right?-1:left>right?1:0;

/** 🚰️ What happens to each service generation when `wanted` is the promoted one: the wanted one stays; a superseded one drains while it has a client (a connection, idle or not) or a plan in flight, and stops only when it has neither. A service without progress for `stallMs` while it still has clients is flagged `stuck` (reported), never ended: the action does not depend on the clock. */
export function drainVerdictV1(input:Readonly<{wanted:DrainGenerationV1;services:readonly DrainServiceV1[];stallMs:number}>):readonly DrainVerdictV1[]{
 return[...input.services].sort((left,right)=>byText(left.generation,right.generation)).map(service=>{
  const busy=service.clients>0||service.inFlight>0;
  if(service.generation===input.wanted)return{generation:service.generation,action:"retain",reason:"wanted",stuck:false};
  return{generation:service.generation,action:busy?"drain":"stop",reason:service.inFlight>0?"in-flight":service.clients>0?"clients":"unused",stuck:busy&&service.stalledMs>=input.stallMs};
 });
}

/** 📌️ The generation of a run: the one it already has, else the one `current` answers now. `current` is read at most once and only at the start, so a promotion after the start never changes a started run. */
export function runGenerationV1(input:Readonly<{started:DrainGenerationV1|undefined;current:()=>DrainGenerationV1}>):DrainGenerationV1{
 return input.started??input.current();
}

/** 🎯️ The processes that cancelling the run `runId` (root process `rootPid`) ends: the root and every descendant that carries the run's owner tag and is not a service; a service and everything below it is never in scope. An unreadable table (`undefined`) makes the scope unknown: only the recorded root. Leaves first. */
export function killScopeV1(input:Readonly<{runId:string;rootPid:number;table:readonly DrainProcessV1[]|undefined}>):DrainKillScopeV1{
 if(input.table===undefined||input.table.length===0)return{pids:[input.rootPid],unknown:true};
 const children=new Map<number,DrainProcessV1[]>();
 for(const row of input.table)children.set(row.ppid,[...children.get(row.ppid)??[],row]);
 const found:{pid:number;depth:number}[]=[{pid:input.rootPid,depth:0}],seen=new Set([input.rootPid]);
 const walk=(pid:number,depth:number):void=>{
  for(const child of children.get(pid)??[]){
   if(seen.has(child.pid)||child.kind==="service")continue;
   seen.add(child.pid);
   if(child.owner===input.runId)found.push({pid:child.pid,depth:depth+1});
   walk(child.pid,depth+1);
  }
 };
 walk(input.rootPid,0);
 return{pids:found.sort((left,right)=>right.depth-left.depth||left.pid-right.pid).map(row=>row.pid),unknown:false};
}

/** 🗃️ Which sealed snapshots a promotion keeps: the current one, every one a live run or a service client names (whatever `keepPrevious` and `quietMs` say), the newest `keepPrevious` unreferenced ones, and any unreferenced one that was not unused for `quietMs` yet; the rest is removed. */
export function retainedGenerationsV1(input:Readonly<{current:string;keepPrevious:number;quietMs:number;snapshots:readonly Readonly<{digest:string;promotedAtMs:number;unusedMs:number}>[];runs:readonly Readonly<{generation:string}>[];clients:readonly Readonly<{generation:string}>[]}>):DrainRetentionV1{
 const runs=new Set(input.runs.map(row=>row.generation)),clients=new Set(input.clients.map(row=>row.generation));
 const keep:{digest:string;reason:"current"|"run"|"client"|"previous"|"young"}[]=[],remove:string[]=[];
 let previous=0;
 for(const row of [...input.snapshots].sort((left,right)=>right.promotedAtMs-left.promotedAtMs||byText(left.digest,right.digest))){
  if(row.digest===input.current)keep.push({digest:row.digest,reason:"current"});
  else if(runs.has(row.digest))keep.push({digest:row.digest,reason:"run"});
  else if(clients.has(row.digest))keep.push({digest:row.digest,reason:"client"});
  else if(previous<input.keepPrevious){previous++;keep.push({digest:row.digest,reason:"previous"});}
  else if(row.unusedMs<input.quietMs)keep.push({digest:row.digest,reason:"young"});
  else remove.push(row.digest);
 }
 return{keep:keep.sort((left,right)=>byText(left.digest,right.digest)),remove:remove.sort(byText)};
}

/** 🛑 Whether `repo service host stop` signals the service: it refuses while clients (run ids) use it, unless forced. */
export function stopVerdictV1(input:Readonly<{clients:readonly string[];force:boolean}>):Readonly<{action:"stop"|"refuse";clients:readonly string[]}>{
 const clients=[...new Set(input.clients)].sort(byText);
 return{action:input.force||clients.length===0?"stop":"refuse",clients};
}

/** 🥇️ What a younger generation does with an older one that is busy or has clients: it waits for it and never ends it; one without progress for `staleMs` is reported as stuck. Idle without clients is none of its business (it ends itself). */
export function predecessorVerdictV1(input:Readonly<{busy:number;clients:number;progressAgeMs:number;staleMs:number}>):Readonly<{action:"wait"|"ignore";stuck:boolean}>{
 const held=input.busy>0||input.clients>0;
 return{action:held?"wait":"ignore",stuck:held&&input.progressAgeMs>=input.staleMs};
}

/** 🪦️ Whether the run that started a service may end it when it gives up while the service boots: only when the service says that no other client is attached (`others` = 0); unknown (`null`) or any other client keeps it. */
export function abandonVerdictV1(input:Readonly<{others:number|null}>):"abandon"|"keep"{
 return input.others===0?"abandon":"keep";
}

/** 💬️ A text of the drain rule in the given languages (both by default, English first), placeholders filled from `values`. */
export function drainTextV1(key:keyof typeof DRAIN_TEXTS_V1,values:Readonly<Record<string,string|number>>,languages:readonly("en"|"de")[]=["en","de"]):string{
 return languages.map(language=>DRAIN_TEXTS_V1[key][language].replace(/\{([A-Za-z]+)\}/gu,(_,name)=>{if(!Object.hasOwn(values,name))throw Error("drain-text-placeholder-missing:"+name);return String(values[name]);})).join("\n");
}

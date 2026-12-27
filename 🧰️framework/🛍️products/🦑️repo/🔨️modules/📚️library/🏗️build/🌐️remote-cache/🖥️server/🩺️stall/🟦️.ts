import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const texts=schema.definitions.Texts.const;

/** 🩺️ The numbers of the self-check, as authored in `./🧬️schema/🔣️.json`. */
export type RemoteCacheStallPolicyV1=Readonly<typeof schema.definitions.Policy.const>;
export const REMOTE_CACHE_STALL_POLICY_V1:RemoteCacheStallPolicyV1=Object.freeze({...schema.definitions.Policy.const});

/** 🪪️ Who holds a slot: what was asked, by which machine, and whether it counts against the share of writes. */
export type RemoteCacheStallHolderV1=Readonly<{method:string;path:string;peer:string;write:boolean}>;

/** 🎟️ One watched exchange: `evicted` resolves when the watch gives its slot away, `done` ends the watch (once). */
export type RemoteCacheStallHeldV1=Readonly<{evicted:Promise<void>;done():void}>;

/** 🩺️ The watch: `hold` per exchange that took a slot, `tick` judges both sets and answers how many holders it released, `abandoned` counts released exchanges whose work has not ended. */
export type RemoteCacheStallWatchV1=Readonly<{hold(holder:RemoteCacheStallHolderV1):RemoteCacheStallHeldV1;tick():number;abandoned():number}>;

const fill=(text:string,values:Readonly<Record<string,string|number>>):string=>text.replace(/\{(\w+)\}/gu,(_all,name:string)=>String(values[name]??""));

/** 🗣️ The answer of a released exchange, English then German. */
export const remoteCacheStallAnswerV1=(seconds:number):string=>`${fill(texts.en.answer,{seconds})} / ${fill(texts.de.answer,{seconds})}`;

/** 🩺️ Creates the self-check of one server: see the schema for the rule. `now` is the clock a test hands in.
 * @see ./🧪️tests/🐍️.py */
export function createRemoteCacheStallWatchV1(input:Readonly<{ceiling:number;writeCeiling:number;report?:(line:string)=>void;policy?:Partial<RemoteCacheStallPolicyV1>;now?:()=>number}>):RemoteCacheStallWatchV1{
 const rules={...REMOTE_CACHE_STALL_POLICY_V1,...input.policy},now=input.now??Date.now;
 type Held={holder:RemoteCacheStallHolderV1;since:number;evict:()=>void};
 const held=new Set<Held>(),lost=new Set<Held>();
 const sets=[{name:"all",limit:input.ceiling,member:(_holder:RemoteCacheStallHolderV1):boolean=>true,fullSince:undefined as number|undefined,finishedAt:0},{name:"write",limit:input.writeCeiling,member:(holder:RemoteCacheStallHolderV1):boolean=>holder.write,fullSince:undefined as number|undefined,finishedAt:0}];
 const named=(rows:readonly Held[],at:number,language:"en"|"de"):string=>{
  const groups=new Map<string,{holder:RemoteCacheStallHolderV1;path:string;count:number;since:number}>();
  for(const {holder,since} of rows){const path=holder.path.replace(/[0-9a-f]{16,}/gu,"*"),key=`${holder.method} ${path} ${holder.peer}`,group=groups.get(key);if(group===undefined)groups.set(key,{holder,path,count:1,since});else{group.count++;group.since=Math.min(group.since,since);}}
  return [...groups.values()].sort((left,right)=>right.count-left.count||left.since-right.since).slice(0,rules.namedGroups).map(group=>fill(texts[language].holder,{count:group.count,method:group.holder.method,path:group.path,peer:group.holder.peer,age:Math.round((at-group.since)/1000)})).join(", ");
 };
 return Object.freeze({
  abandoned:()=>lost.size,
  hold(holder){
   let evict!:()=>void;const evicted=new Promise<void>(done=>{evict=done;}),row:Held={holder,since:now(),evict};held.add(row);
   return Object.freeze({evicted,done:()=>{
    lost.delete(row);if(!held.delete(row))return;
    for(const set of sets)if(set.member(holder))set.finishedAt=now();
   }});
  },
  tick(){
   const at=now();let released=0;
   for(const set of sets){
    const members=[...held].filter(row=>set.member(row.holder));
    if(members.length<set.limit){set.fullSince=undefined;continue;}
    const stalledSince=Math.max(set.fullSince??=at,set.finishedAt);
    if(at-stalledSince<rules.stallMilliseconds)continue;
    const old=members.filter(row=>at-row.since>=rules.stallMilliseconds);if(old.length===0)continue;
    const values=(language:"en"|"de")=>fill(texts[language].stalled,{held:members.length,limit:set.limit,set:set.name,seconds:Math.round((at-stalledSince)/1000),released:old.length,abandoned:lost.size,holders:named(members,at,language)});
    try{input.report?.(`${values("en")} / ${values("de")}`);}catch{}
    for(const row of old){held.delete(row);lost.add(row);row.evict();released++;}
    set.fullSince=undefined;
   }
   return released;
  },
 });
}

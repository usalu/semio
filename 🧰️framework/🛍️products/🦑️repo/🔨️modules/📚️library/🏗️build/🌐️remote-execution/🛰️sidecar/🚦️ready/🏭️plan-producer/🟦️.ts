import{spawn}from"node:child_process";
import{createHash}from"node:crypto";
import{mkdirSync,readFileSync,readdirSync,renameSync,rmSync,writeFileSync}from"node:fs";
import{dirname,join}from"node:path";
import{planCeilingMegabytesV1,type PlanPeerV1}from"../🧮️plan-funding/🟦️.ts";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};

/** 🏭️ The declared policy of the plan producer of last resort.
 * @see ./🧬️schema/🔣️.json */
export const PLAN_PRODUCER_POLICY_V1=Object.freeze(schema.definitions.Policy.const);

export type PlanWantV1=Readonly<{version:1;origin:string;atMs:number;neededMegabytes:number;arguments:readonly string[]}>;
export type PlanProducerReasonV1=(typeof PLAN_PRODUCER_POLICY_V1.reasons)[number];
export type PlanProducerChoiceV1=Readonly<{action:"produce";key:string;arguments:readonly string[];neededMegabytes:number;origins:readonly string[]}>|Readonly<{action:"idle";reason:PlanProducerReasonV1;unfundable:readonly string[]}>;

/** 🔑️ The key of a plan shape: the digest of the stage arguments, the same on every machine. */
export function planShapeKeyV1(args:readonly string[]):string{return createHash("sha256").update(JSON.stringify(args)).digest("hex").slice(0,16);}

/** 📝️ The want a worker leaves in the group store while it waits for a plan it cannot fund. */
export function planWantV1(input:Readonly<{origin:string;now:number;neededMegabytes:number;arguments:readonly string[]}>):PlanWantV1{return Object.freeze({version:1,origin:input.origin,atMs:input.now,neededMegabytes:Math.ceil(input.neededMegabytes),arguments:[...input.arguments]});}

const wholeV1=(value:unknown):value is number=>typeof value==="number"&&Number.isSafeInteger(value)&&value>0;
const wantOfV1=(value:unknown):PlanWantV1|null=>{
 if(value===null||typeof value!=="object")return null;
 const row=value as Record<string,unknown>;
 return row.version===1&&typeof row.origin==="string"&&row.origin!==""&&wholeV1(row.atMs)&&wholeV1(row.neededMegabytes)&&Array.isArray(row.arguments)&&row.arguments.length>0&&row.arguments.every(item=>typeof item==="string")?Object.freeze({version:1,origin:row.origin,atMs:row.atMs,neededMegabytes:row.neededMegabytes,arguments:row.arguments as string[]}):null;
};

/** 🧮️ What the producer does: among the shapes wanted by fresh rows of other origins (the largest need per shape, the largest need first) the first it can carry (its ceiling), that no fresh ready worker can fund, that is not claimed and was not produced within the settle time of the newest want; otherwise it idles with the first reason it met and names the shapes no machine can carry.
 * @see ./🧪️tests/🟦️.ts */
export function planProducerChoiceV1(input:Readonly<{wants:readonly PlanWantV1[];self:string;ceilingMegabytes:number;peers:readonly PlanPeerV1[];claim:Readonly<{key:string;atMs:number}>|null;produced:Readonly<Record<string,number>>;now:number}>):PlanProducerChoiceV1{
 const P=PLAN_PRODUCER_POLICY_V1,shapes=new Map<string,{key:string;arguments:readonly string[];need:number;at:number;origins:Set<string>}>();
 for(const want of input.wants){
  if(want.origin===input.self||input.now-want.atMs>P.wantFreshMilliseconds)continue;
  const key=planShapeKeyV1(want.arguments),shape=shapes.get(key)??{key,arguments:want.arguments,need:0,at:0,origins:new Set<string>()};
  shape.need=Math.max(shape.need,want.neededMegabytes);shape.at=Math.max(shape.at,want.atMs);shape.origins.add(want.origin);shapes.set(key,shape);
 }
 const ordered=[...shapes.values()].sort((first,second)=>second.need-first.need||(first.key<second.key?-1:first.key>second.key?1:0)).slice(0,P.shapesMaximum),unfundable:string[]=[];
 let reason:PlanProducerReasonV1|undefined;
 for(const shape of ordered){
  const skip=(why:PlanProducerReasonV1)=>{reason??=why;};
  if(shape.need>input.ceilingMegabytes){unfundable.push(shape.key);skip("own-ceiling");continue;}
  if(input.peers.some(peer=>peer.origin!==input.self&&peer.ready&&peer.ageMilliseconds<=P.peerFreshMilliseconds&&peer.ceilingMegabytes>=shape.need)){skip("worker-can");continue;}
  if(input.claim!==null&&input.claim.key===shape.key&&input.now-input.claim.atMs<P.claimFreshMilliseconds){skip("claimed");continue;}
  const done=input.produced[shape.key];
  if(done!==undefined&&shape.at-done<P.settleMilliseconds){skip("settling");continue;}
  return Object.freeze({action:"produce",key:shape.key,arguments:shape.arguments,neededMegabytes:shape.need,origins:[...shape.origins].sort()});
 }
 return Object.freeze({action:"idle",reason:reason??"no-wants",unfundable});
}

/** 👥️ The peers that are no worker: an origin with a `memory.json` and no readable `ready.json` is the group server. Its physical memory gives its ceiling, it is ready to produce while its memory row is fresh. */
export function readServerPlanPeersV1(input:Readonly<{store:string;now:number;list?:(directory:string)=>readonly string[];read?:(file:string)=>string}>):readonly PlanPeerV1[]{
 const P=PLAN_PRODUCER_POLICY_V1,list=input.list??(directory=>readdirSync(directory)),read=input.read??(file=>readFileSync(file,"utf8")),base=join(input.store,"v1","origins"),rows:PlanPeerV1[]=[];
 let origins:readonly string[]=[];
 try{origins=list(base);}catch{return rows;}
 for(const origin of origins){
  try{
   try{read(join(base,origin,P.statusName));continue;}catch{}
   const memory=JSON.parse(read(join(base,origin,P.memoryName))) as {atMs?:unknown;absent?:unknown;host?:{totalMegabytes?:unknown}},total=Number(memory.host?.totalMegabytes),at=Number(memory.atMs);
   if(memory.absent===true||!(total>0)||!Number.isFinite(at))continue;
   rows.push({origin,ceilingMegabytes:planCeilingMegabytesV1(total),ready:true,ageMilliseconds:Math.max(0,input.now-at)});
  }catch{}
 }
 return rows;
}

/** 📥️ The fresh wants of the other origins of the group store; a row that cannot be read is no want. */
export function readPlanWantsV1(input:Readonly<{store:string;self:string;now:number;list?:(directory:string)=>readonly string[];read?:(file:string)=>string}>):readonly PlanWantV1[]{
 const P=PLAN_PRODUCER_POLICY_V1,list=input.list??(directory=>readdirSync(directory)),read=input.read??(file=>readFileSync(file,"utf8")),base=join(input.store,"v1","origins"),rows:PlanWantV1[]=[];
 let origins:readonly string[]=[];
 try{origins=list(base);}catch{return rows;}
 for(const origin of origins){
  if(origin===input.self)continue;
  try{const want=wantOfV1(JSON.parse(read(join(base,origin,P.wantedName))));if(want!==null&&want.origin===origin&&input.now-want.atMs<=P.wantFreshMilliseconds)rows.push(want);}catch{}
 }
 return rows;
}

/** 🗣️ A bilingual line of the producer: `key` names the text of the schema. */
export function planProducerLineV1(key:keyof typeof schema.definitions.Texts.const.en,fields:Readonly<Record<string,string|number>>):string{
 const texts=schema.definitions.Texts.const,line=(language:"en"|"de")=>Object.entries(fields).reduce((text,[name,value])=>text.replaceAll(`{${name}}`,String(value)),texts[language][key]);
 return`${line("en")} / ${line("de")}`;
}

export type PlanPassV1="next"|"done"|"failed";
export type PlanProduceV1=(request:Readonly<{arguments:readonly string[];neededMegabytes:number;pass:number;signal:AbortSignal}>)=>Promise<number>;

/** 🔁️ What follows the exit codes of the passes run so far: a failed pass ends the production, the last declared pass completes it, otherwise the next pass runs. The first pass reads and seals the plan; the later pass is served from the sealed plan by a lean process, which is the only process under the memory bound of a publication and so offers it to the fleet.
 * @see ./🧪️tests/🟦️.ts */
export function planPassNextV1(exits:readonly number[]):PlanPassV1{
 if(exits.some(code=>code!==0))return"failed";
 return exits.length>=PLAN_PRODUCER_POLICY_V1.passes?"done":"next";
}
export type PlanProducerOutcomeV1="produced"|"failed"|"cancelled"|`idle:${PlanProducerReasonV1}`;

/** 🏭️ The producer of last resort of the group server: one `tick` reads the wants, decides, claims, produces through `produce` (an exit code, `0` is success), publishes nothing itself (the plan service of the produced run publishes to the fleet exchange) and remembers the production so the same shape is not produced again within the settle time. One plan at a time, never throws, cancelled by the signal.
 * @see ./🧪️tests/🟦️.ts */
export function createPlanProducerV1(input:Readonly<{store:string;origin:string;ceilingMegabytes:number;now?:()=>number;signal:AbortSignal;produce:PlanProduceV1;say:(line:string)=>void;list?:(directory:string)=>readonly string[];read?:(file:string)=>string;write?:(file:string,text:string)=>void;remove?:(file:string)=>void}>):Readonly<{tick():Promise<PlanProducerOutcomeV1>}>{
 const P=PLAN_PRODUCER_POLICY_V1,now=input.now??Date.now,read=input.read??(file=>readFileSync(file,"utf8")),own=join(input.store,"v1","origins",input.origin),claimFile=join(own,P.claimName),producedFile=join(own,P.producedName);
 const write=input.write??((file:string,text:string)=>{mkdirSync(dirname(file),{recursive:true});const temporary=`${file}.${process.pid}.tmp`;writeFileSync(temporary,text);renameSync(temporary,file);}),remove=input.remove??((file:string)=>{rmSync(file,{force:true});});
 const told=new Set<string>();
 let running=false;
 const json=<T>(file:string,fallback:T):T=>{try{return JSON.parse(read(file)) as T;}catch{return fallback;}};
 return Object.freeze({async tick():Promise<PlanProducerOutcomeV1>{
  if(running)return"idle:claimed";
  running=true;
  try{
   const at=now(),claim=json<{key?:string;atMs?:number}|null>(claimFile,null),rows=json<{rows?:Record<string,number>}>(producedFile,{}),produced=rows.rows??{};
   const choice=planProducerChoiceV1({wants:readPlanWantsV1({store:input.store,self:input.origin,now:at,...input.list===undefined?{}:{list:input.list},read}),self:input.origin,ceilingMegabytes:input.ceilingMegabytes,peers:readWorkerPeersV1(input.store,at,input.list,read),claim:typeof claim?.key==="string"&&typeof claim.atMs==="number"?{key:claim.key,atMs:claim.atMs}:null,produced,now:at});
   if(choice.action==="idle"){
    for(const key of choice.unfundable)if(!told.has(key)){told.add(key);const want=readPlanWantsV1({store:input.store,self:input.origin,now:at,...input.list===undefined?{}:{list:input.list},read}).find(row=>planShapeKeyV1(row.arguments)===key);if(want!==undefined)input.say(planProducerLineV1("unfundable",{arguments:want.arguments.join(" "),needed:want.neededMegabytes,ceiling:input.ceilingMegabytes}));}
    return`idle:${choice.reason}`;
   }
   const shown=choice.arguments.join(" ");
   write(claimFile,JSON.stringify({version:1,key:choice.key,atMs:at,pid:process.pid}));
   input.say(planProducerLineV1("start",{arguments:shown,needed:choice.neededMegabytes,ceiling:input.ceilingMegabytes,origins:choice.origins.join(", ")}));
   try{
    const exits:number[]=[];
    while(planPassNextV1(exits)==="next"){
     if(exits.length>0)input.say(planProducerLineV1("offering",{arguments:shown,pass:exits.length+1,passes:P.passes}));
     exits.push(await input.produce({arguments:choice.arguments,neededMegabytes:choice.neededMegabytes,pass:exits.length+1,signal:input.signal}));
     if(input.signal.aborted){input.say(planProducerLineV1("cancelled",{arguments:shown}));return"cancelled";}
    }
    if(planPassNextV1(exits)==="failed"){input.say(planProducerLineV1("failed",{arguments:shown,reason:`exit ${exits[exits.length-1]}${exits.length>1?` (pass ${exits.length})`:""}`}));write(producedFile,JSON.stringify({version:1,rows:keep({...produced,[choice.key]:now()})}));return"failed";}
    write(producedFile,JSON.stringify({version:1,rows:keep({...produced,[choice.key]:now()})}));
    input.say(planProducerLineV1("done",{arguments:shown}));
    return"produced";
   }catch(error){
    if(input.signal.aborted){input.say(planProducerLineV1("cancelled",{arguments:shown}));return"cancelled";}
    input.say(planProducerLineV1("failed",{arguments:shown,reason:String((error as Error).message).slice(0,200)}));
    write(producedFile,JSON.stringify({version:1,rows:keep({...produced,[choice.key]:now()})}));
    return"failed";
   }finally{try{remove(claimFile);}catch{}}
  }catch{return"failed";}
  finally{running=false;}
 }});
}

const keep=(rows:Readonly<Record<string,number>>):Record<string,number>=>Object.fromEntries(Object.entries(rows).sort((first,second)=>second[1]-first[1]).slice(0,PLAN_PRODUCER_POLICY_V1.shapesMaximum*4));
const readWorkerPeersV1=(store:string,at:number,list:((directory:string)=>readonly string[])|undefined,read:(file:string)=>string):readonly PlanPeerV1[]=>{
 const P=PLAN_PRODUCER_POLICY_V1,base=join(store,"v1","origins"),rows:PlanPeerV1[]=[];
 let origins:readonly string[]=[];
 try{origins=(list??(directory=>readdirSync(directory)))(base);}catch{return rows;}
 for(const origin of origins){
  try{
   const memory=JSON.parse(read(join(base,origin,P.memoryName))) as {host?:{totalMegabytes?:unknown}},status=JSON.parse(read(join(base,origin,P.statusName))) as {ready?:unknown;updatedMs?:unknown},total=Number(memory.host?.totalMegabytes),updated=Number(status.updatedMs);
   if(total>0&&Number.isFinite(updated))rows.push({origin,ceilingMegabytes:planCeilingMegabytesV1(total),ready:status.ready===true,ageMilliseconds:Math.max(0,at-updated)});
  }catch{}
 }
 return rows;
};

/** 🚀️ The production port of the producer: runs the repo command of the wanted stage as a dry run (it plans the graph and executes nothing) at the lowest capacity priority under the policy `current`, so the plan service publishes the plan to the fleet exchange; stops the child with the signal and answers its exit code.
 * @see ./🧪️tests/🟦️.ts */
export function realPlanProduceV1(input:Readonly<{repo:string;root:string;environment:Readonly<Record<string,string|undefined>>;spawnProcess?:typeof spawn}>):PlanProduceV1{
 const P=PLAN_PRODUCER_POLICY_V1,start=input.spawnProcess??spawn;
 return request=>new Promise<number>((done,fail)=>{
  const child=start(input.repo,[...request.arguments,P.dryRunArgument],{cwd:input.root,env:{...input.environment,[P.capacityPriorityEnvironment]:P.capacityPriority,[P.graphPolicyEnvironment]:P.graphPolicy},stdio:"ignore",windowsHide:true});
  const stop=()=>{try{child.kill();}catch{}};
  request.signal.addEventListener("abort",stop,{once:true});
  child.once("error",error=>{request.signal.removeEventListener("abort",stop);fail(error);});
  child.once("exit",code=>{request.signal.removeEventListener("abort",stop);done(code??1);});
  if(request.signal.aborted)stop();
 });
}

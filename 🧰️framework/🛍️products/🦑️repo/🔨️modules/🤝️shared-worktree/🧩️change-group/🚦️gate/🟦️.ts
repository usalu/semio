/** 🚦️ The compile gate of a closed change set: the members are planned into checks that run on workers from the author's content, and the set is red only when it is to blame. Nothing is compiled here; every effect is behind `GatePortsV1`.
 * @see ./🧬️schema/🔣️.json */
import type {GroupProblemV1} from "../🟦️.ts";
import type {GateTaxonomyV1} from "./🏷️taxonomy/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import catalogue from "./📖️texts/🔣️.json" with {type:"json"};

/** 📏️ The policy of the gate, declared as a constant of the schema. */
export const GATE_POLICY_V1=Object.freeze(schema.definitions.GatePolicy.const);
export type GatePolicyV1=typeof GATE_POLICY_V1;
/** 🏷️ Why a set left without a verdict, countable. */
export type GateCauseV1="no-worker"|"refused"|"timeout"|"worker-lost";
/** 📜️ The verdict of a set; `reason` is a key of the gate texts. */
export type GateVerdictV1=Readonly<{kind:"passed"|"unchecked"|"red"|"stale";reason:string;problems:readonly GroupProblemV1[];cause?:GateCauseV1;detail?:string}>;
/** ❓️ What the members ask to be looked up before a plan. */
export type GateQueryV1=Readonly<{typescript:readonly string[];importersOf:readonly string[];rust:readonly string[]}>;
/** 📦️ A crate with its Cargo workspace and direct dependents. */
export type GateCrateV1=Readonly<{name:string;manifest:string;directory:string;workspace:string;dependents:readonly string[];roots?:readonly string[]}>;
/** 🧾️ The looked-up facts a plan is made from. */
export type GateFactsV1=Readonly<{importers:Readonly<Record<string,readonly string[]>>;owners:Readonly<Record<string,string>>;crates:readonly GateCrateV1[]}>;
/** ☑️ One check on a worker; `scope` holds the crate directories of a `cargo` check. */
export type GateCheckV1=Readonly<{id:string;kind:"typecheck"|"cargo";paths:readonly string[];scope:readonly string[]}>;
/** 🐞️ The errors of a finished check and the crate directories it never compiled. */
export type GateResultV1=Readonly<{errors:readonly GroupProblemV1[];blocked:readonly string[]}>;
/** 🕳️ No verdict from a worker, with its cause. */
export type GateNoneV1=Readonly<{kind:"none";cause:GateCauseV1;reason:string}>;
/** ✋️ No check can say anything until something beside the set changes: the set stays, without blaming it. */
export type GateHeldV1=Readonly<{kind:"held";reason:"lockUnfit";problems:readonly GroupProblemV1[]}>;
/** 📨️ The answer of one check. */
export type GateRunV1=Readonly<{kind:"done"}&GateResultV1>|GateHeldV1|GateNoneV1;
/** 🌿️ Which failing files were clean without the set. */
export type GateGreenV1=Readonly<{kind:"done";green:readonly string[]}>|GateNoneV1;
/** 🗃️ Everything known about a running gate, the input of the verdict. */
export type GateStateV1=Readonly<{members:readonly string[];checks:readonly GateCheckV1[];results:Readonly<Record<string,GateResultV1>>;green:Readonly<Record<string,boolean>>;causes:Readonly<Record<string,GateCauseV1>>;changed:readonly string[];expired:boolean;local?:Omit<GateTaxonomyV1,"red">}>;
/** 📶️ One progress event of a running gate. */
export type GateProgressV1=Readonly<{stage:"names"|"taxonomy"|"frozen"|"planned"|"checking"|"baseline"|"retry"|"output"|"done";elapsedMs:number;check?:string;cause?:GateCauseV1;text?:string}>;

/** 🔌️ Every effect of the gate: clock, content hash of a member, the names the set breaks, the facts to plan from, a check on a worker, whether failing files were green without the set, and progress. */
export type GatePortsV1=Readonly<{
 now():number;
 sleep(milliseconds:number,signal?:AbortSignal):Promise<void>;
 hash(path:string):string|null;
 plan(query:GateQueryV1,signal:AbortSignal):Promise<GateFactsV1>;
 run(check:GateCheckV1,signal:AbortSignal):Promise<GateRunV1>;
 greenBefore(check:GateCheckV1,files:readonly string[],signal:AbortSignal):Promise<GateGreenV1>;
 progress?(event:GateProgressV1):void;
 names?(members:readonly string[],signal:AbortSignal):Promise<readonly GroupProblemV1[]>;
 taxonomy?(members:readonly string[],signal:AbortSignal):Promise<GateTaxonomyV1|undefined>;
 frozen?(members:readonly string[],signal:AbortSignal):Promise<GateTaxonomyV1|undefined>;
 policy?:GatePolicyV1;
}>;

const texts=catalogue.messages;

/** 🔑️ The keys of the gate texts. */
export type GateTextKeyV1=keyof typeof texts;

/** 🗣️ One text of the gate with its placeholders filled, in English and German. */
export function gateTextV1(key:GateTextKeyV1,values:Readonly<Record<string,string|number>>={}):Readonly<{en:string;de:string}>{
 const fill=(text:string):string=>text.replace(/\{(\w+)\}/gu,(_,name:string)=>String(values[name]??`{${name}}`));
 return {en:fill(texts[key].en),de:fill(texts[key].de)};
}

/** 🚫️ A set the gate does not take: it lacks files, so it is not closed. */
export class GateRefusalV1 extends Error{
 readonly problems:readonly GroupProblemV1[];
 constructor(problems:readonly GroupProblemV1[]){super(gateTextV1("missing",{count:problems.length}).en);this.problems=problems;}
}

const sorted=(values:Iterable<string>):string[]=>[...new Set(values)].sort();
const inside=(path:string,directory:string):boolean=>directory===""||path.startsWith(directory+"/");
const extensionOf=(path:string):string=>{const name=path.slice(path.lastIndexOf("/")+1),at=name.lastIndexOf(".");return at<0?"":name.slice(at);};

/** 🔎️ What has to be asked about the members: the scripts, the members whose importers must be checked in their place (deleted scripts and data files) and the Rust files; documents, texts and tickets ask nothing. */
export function gateQueryV1(members:readonly string[],present:ReadonlySet<string>,policy:GatePolicyV1=GATE_POLICY_V1):GateQueryV1{
 const typescript:string[]=[],importersOf:string[]=[],rust:string[]=[];
 for(const path of sorted(members)){
  const parts=path.split("/"),extension=extensionOf(path);
  if(parts.some(part=>policy.ignoredSegments.includes(part)))continue;
  if(policy.rustExtensions.includes(extension)||parts.at(-1)===policy.rustManifest)rust.push(path);
  else if(policy.typescriptExtensions.includes(extension)){typescript.push(path);if(!present.has(path))importersOf.push(path);}
  else if(policy.dataExtensions.includes(extension)&&!parts.some(part=>policy.documentSegments.includes(part)))importersOf.push(path);
 }
 return {typescript,importersOf,rust};
}

/** 🗺️ The checks of a set: one type check of the present scripts and the importers of the others (the checker adds the importers of the present ones), and one `cargo check` per Cargo workspace of the member crates and their direct dependents. */
export function gatePlanV1(members:readonly string[],present:ReadonlySet<string>,facts:GateFactsV1,policy:GatePolicyV1=GATE_POLICY_V1):readonly GateCheckV1[]{
 const query=gateQueryV1(members,present,policy),checks:GateCheckV1[]=[];
 const scripts=sorted([...query.typescript.filter(path=>present.has(path)),...query.importersOf.flatMap(member=>facts.importers[member]??[])]);
 if(scripts.length)checks.push({id:"typecheck",kind:"typecheck",paths:scripts,scope:[]});
 const crates=new Map(facts.crates.map(row=>[row.name,row])),owners=query.rust.flatMap(path=>facts.owners[path]??[]),wanted=sorted([...owners,...owners.flatMap(name=>crates.get(name)!.dependents)]).map(name=>crates.get(name)!);
 for(const workspace of sorted(wanted.map(row=>row.workspace))){
  const rows=wanted.filter(row=>row.workspace===workspace);
  checks.push({id:"cargo:"+workspace,kind:"cargo",paths:sorted(rows.map(row=>row.manifest)),scope:sorted(rows.flatMap(row=>[row.directory,...row.roots??[]]))});
 }
 return checks;
}

/** ⚖️ Whose error it is: a member's, a file that refers to a member (every file a type check prints is a member or an importer; a file of a member crate or of a dependent) or one elsewhere. */
export function gateBlameV1(check:GateCheckV1,members:ReadonlySet<string>,path:string):"member"|"referrer"|"elsewhere"{
 if(members.has(path))return "member";
 return (check.kind==="typecheck"?path!=="":check.scope.some(directory=>inside(path,directory)))?"referrer":"elsewhere";
}

const UNCHECKED:Readonly<Record<GateCauseV1,GateTextKeyV1>>={"no-worker":"uncheckedNoWorker",refused:"uncheckedRefused",timeout:"uncheckedTimeout","worker-lost":"uncheckedWorkerLost"};

/** 🧑‍⚖️ The verdict of what is known, `undefined` while it is open. A changed member drops everything; a red error never expires; a check without a result, with a referrer not yet judged or with a crate it never compiled stays open until the wait ends. */
export function gateVerdictV1(state:GateStateV1):GateVerdictV1|undefined{
 if(state.changed.length)return {kind:"stale",reason:"stale",problems:[]};
 const members=new Set(state.members),red:GroupProblemV1[]=[],other:GroupProblemV1[]=[...state.local?.elsewhere??[]],open:string[]=[];
 for(const check of state.checks){
  const result=state.results[check.id];
  if(result===undefined){open.push(check.id);continue;}
  let unknown=false;
  for(const error of result.errors){
   const blame=gateBlameV1(check,members,error.path);
   if(blame==="member"||blame==="referrer"&&state.green[error.path]===true)red.push(error);
   else{other.push(error);unknown||=blame==="referrer"&&state.green[error.path]===undefined;}
  }
  if(unknown||result.blocked.length>0)open.push(check.id);
 }
 if(red.length)return {kind:"red",reason:"red",problems:[...red,...other]};
 if(!open.length&&state.local?.unread!==undefined)return {kind:"unchecked",reason:"uncheckedTaxonomy",problems:other,cause:"refused"};
 if(!open.length)return {kind:"passed",reason:other.length?"passedElsewhere":state.checks.length||state.local?"passed":"nothing",problems:other};
 if(!state.expired)return undefined;
 const cause=open.flatMap(id=>state.causes[id]??[])[0]??"timeout";
 return {kind:"unchecked",reason:UNCHECKED[cause],problems:other,cause};
}

/** 🏁️ Runs the gate of a closed set. A lost, refused or missing worker is asked again until the wait of the policy ends; then the set is `unchecked` with the cause. An edit of a member is `stale`, the signal ends everything. */
export function runGateV1(set:Readonly<{group:string;members:readonly string[];missing?:readonly GroupProblemV1[]}>,ports:GatePortsV1,signal:AbortSignal):Promise<GateVerdictV1>{
 if(signal.aborted)return Promise.reject(signal.reason);
 if(set.missing?.length)return Promise.reject(new GateRefusalV1(set.missing));
 const policy=ports.policy??GATE_POLICY_V1,started=ports.now(),deadline=started+policy.deadlineMs,members=sorted(set.members),before=new Map(members.map(path=>[path,ports.hash(path)])),present=new Set(members.filter(path=>before.get(path)!==null));
 const results:Record<string,GateResultV1>={},green:Record<string,boolean>={},causes:Record<string,GateCauseV1>={},details:Record<string,string>={},own=new AbortController(),all=AbortSignal.any([signal,own.signal]);
 let checks:readonly GateCheckV1[]|undefined,local:GateStateV1["local"];
 const report=(event:Omit<GateProgressV1,"elapsedMs">):void=>ports.progress?.({...event,elapsedMs:ports.now()-started});
 return new Promise((resolve,reject)=>{
  const end=():void=>{own.abort();signal.removeEventListener("abort",cancel);};
  const cancel=():void=>{end();reject(signal.reason);};
  const settle=():void=>{
   if(all.aborted)return;
   const changed=members.filter(path=>ports.hash(path)!==before.get(path)),expired=ports.now()>=deadline;
   if(checks===undefined&&!changed.length&&!expired)return;
   const open=checks??[{id:"plan",kind:"typecheck",paths:[],scope:[]} as const],verdict=gateVerdictV1({members,checks:open,results,green,causes,changed,expired,...local?{local}:{}});
   if(verdict===undefined)return;
   const detail=verdict.kind!=="unchecked"?undefined:verdict.reason==="uncheckedTaxonomy"?local?.unread:open.flatMap(check=>details[check.id]??[])[0];
   report({stage:"done"});end();resolve(detail===undefined?verdict:{...verdict,detail});
  };
  const persist=async<T extends {kind:"done"|"held"}>(id:string,attempt:()=>Promise<T|GateNoneV1>):Promise<T>=>{
   for(;;){
    all.throwIfAborted();
    let answer:T|GateNoneV1;
    try{answer=await attempt();}catch(error){all.throwIfAborted();answer={kind:"none",cause:"worker-lost",reason:String(error)};}
    all.throwIfAborted();
    if(answer.kind!=="none")return answer;
    causes[id]=answer.cause;details[id]=answer.reason;report({stage:"retry",check:id,cause:answer.cause});
    await ports.sleep(policy.retryMs,all);
   }
  };
  const judge=async(check:GateCheckV1):Promise<void>=>{
   const run=await persist(check.id,()=>{report({stage:"checking",check:check.id});return ports.run(check,all);});
   if(run.kind==="held"){
    if(members.some(path=>ports.hash(path)!==before.get(path))){settle();return;}
    report({stage:"done"});end();resolve({kind:"red",reason:run.reason,problems:run.problems});return;
   }
   results[check.id]={errors:run.errors,blocked:run.blocked};
   if(run.blocked.length){causes[check.id]="refused";details[check.id]="blocked";}
   settle();
   const suspects=sorted(run.errors.map(error=>error.path).filter(path=>green[path]===undefined&&gateBlameV1(check,new Set(members),path)==="referrer"));
   if(all.aborted||!suspects.length)return;
   const base=await persist(check.id,()=>{report({stage:"baseline",check:check.id});return ports.greenBefore(check,suspects,all);});
   for(const path of suspects)green[path]=base.green.includes(path);
   settle();
  };
  const work=async():Promise<void>=>{
   if(ports.names){
    report({stage:"names"});
    const found=await ports.names(members,all).catch(error=>{all.throwIfAborted();report({stage:"names",text:String(error)});return [];});
    all.throwIfAborted();
    if(found.length){
     if(members.some(path=>ports.hash(path)!==before.get(path))){settle();return;}
     report({stage:"done"});end();resolve({kind:"red",reason:"names",problems:found});return;
    }
   }
   for(const stage of ["frozen","taxonomy"] as const){
    if(!ports[stage])continue;
    report({stage});
    const found=await ports[stage](members,all).catch((error):GateTaxonomyV1=>{all.throwIfAborted();return {red:[],elsewhere:[],unread:String(error)};});
    all.throwIfAborted();
    if(found?.red.length){
     if(members.some(path=>ports.hash(path)!==before.get(path))){settle();return;}
     report({stage:"done"});end();resolve({kind:"red",reason:stage,problems:[...found.red,...local?.elsewhere??[],...found.elsewhere]});return;
    }
    if(found)local={elsewhere:[...local?.elsewhere??[],...found.elsewhere],...found.unread===undefined?local?.unread===undefined?{}:{unread:local.unread}:{unread:found.unread}};
   }
   const query=gateQueryV1(members,present,policy),asks=query.typescript.length+query.importersOf.length+query.rust.length;
   const facts=asks?(await persist("plan",async()=>({kind:"done" as const,facts:await ports.plan(query,all)}))).facts:{importers:{},owners:{},crates:[]};
   checks=gatePlanV1(members,present,facts,policy);report({stage:"planned"});settle();
   await Promise.all(checks.map(judge));
  };
  const watch=async():Promise<void>=>{
   while(!all.aborted){
    await ports.sleep(Math.max(1,Math.min(policy.watchMs,deadline-ports.now())),all);
    settle();
   }
  };
  signal.addEventListener("abort",cancel,{once:true});
  const failed=(error:unknown):void=>{if(!all.aborted){end();reject(error);}};
  void work().catch(failed);
  void watch().catch(failed);
 });
}

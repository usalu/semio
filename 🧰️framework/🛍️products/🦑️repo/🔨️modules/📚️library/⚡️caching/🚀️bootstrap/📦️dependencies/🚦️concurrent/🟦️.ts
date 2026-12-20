import {join} from "node:path";
import {compileJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {generationCanonicalJsonV1,generationSha256V1} from "../🧾️generation/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import generationSchema from "../🧾️generation/🧬️schema/🔣️.json" with {type:"json"};
import {declareFormatStampV1} from "../../../../🏗️build/🧷️format-stamps/🟨️.mjs";
import { refuseCachingV1 } from "../../../📖️texts/🟦️.ts";

declareFormatStampV1("dependency.walk",generationSchema);

const protocol=schema.$defs.Protocol.const,texts=schema.$defs.Texts.const as Readonly<Record<string,Readonly<Record<string,string>>>>,schemaOf=(name:string)=>compileJsonSchemaSubset((schema.$defs as Record<string,unknown>)[name] as never,schema as never);
const pointerSchema=schemaOf("Pointer"),eventSchema=schemaOf("Event");

/** 🚦️ Names the closed neutral contract (the schema) every concurrent dependency phase, lease name, pointer, retention rule and text follows. */
export const concurrentProtocolV1=protocol;
/** 🔑️ Is the closed set of leases a dependency build coordinates with its readers. */
export type ConcurrentLeaseKindV1="build"|"bindings"|"writer";
/** 🧭️ Is the closed set of phases a dependency operation passes through. */
export type ConcurrentPhaseV1=keyof typeof protocol.phases;

/** 🏷️ Names one workspace lease; the bindings gate keeps the name the readers already hold shared. */
export function concurrentLeaseResourceV1(kind:ConcurrentLeaseKindV1,workspace:string):string{
 if(kind!=="build"&&kind!=="bindings"&&kind!=="writer")throw Error("Closed concurrent lease kind required");
 if(typeof workspace!=="string"||!workspace.length||workspace.includes("\0"))throw Error("Concrete workspace root required");
 return protocol.resources[kind]+workspace;
}
/** 📌️ Names the lease a reader holds shared on one generation and a collector tries exclusively before removing it. */
export function concurrentPinResourceV1(workspace:string,generation:string):string{
 const prefix=generation.slice(0,20);
 if(!/^[a-f0-9]{20}$/u.test(prefix)||typeof workspace!=="string"||!workspace.length)throw Error("Concrete generation prefix required");
 return protocol.resources.pin+workspace+":"+prefix;
}
/** 🧷️ Reduces generations (complete, or already reduced to their physical directory name) to the sorted distinct names a holder pins. */
export function concurrentPinNamesV1(generations:readonly string[]):readonly string[]{
 const names=new Set<string>();
 for(const generation of generations){if(!/^[a-f0-9]{20}(?:[a-f0-9]{44})?$/u.test(generation))throw Error("Complete generation required");names.add(generation.slice(0,20));}
 return Object.freeze([...names].sort());
}

/** 📍️ Is one atomically replaced record of which immutable generation a scope currently publishes and what it retired when. */
export type ConcurrentPointerV1=Readonly<{version:1;purpose:"dependency-generation-pointer";scope:string;generation:string;epoch:number;publishedAtMs:number;bytes:number;retired:readonly Readonly<{generation:string;atMs:number}>[];sha256:string}>;
const sealPointer=(body:Omit<ConcurrentPointerV1,"sha256">):ConcurrentPointerV1=>Object.freeze({...body,sha256:generationSha256V1(generationCanonicalJsonV1(body))});
/** 📛️ Names the file of one scope's pointer without trusting the scope text as a path. */
export function concurrentPointerNameV1(scope:string):string{
 if(typeof scope!=="string"||!scope.length||scope.length>256)throw Error("Bounded scope required");
 return generationSha256V1(scope).slice(0,protocol.pointer.scopeKeyUnits)+protocol.pointer.suffix;
}
/** ➡️ Seals the pointer that follows `previous` when a scope switches to `generation` of `bytes` physical size (0 when unknown); republishing the same generation changes nothing and the clock never moves backwards. */
export function sealConcurrentPointerV1(previous:ConcurrentPointerV1|null,scope:string,generation:string,nowMs:number,bytes:number):ConcurrentPointerV1{
 if(!/^[a-f0-9]{64}$/u.test(generation)||!Number.isSafeInteger(nowMs)||nowMs<0||!Number.isSafeInteger(bytes)||bytes<0)throw Error("Complete generation, clock and size required");
 if(previous&&previous.scope!==scope)throw Error("Pointer of the same scope required");
 if(previous&&previous.generation===generation)return previous;
 const at=Math.max(nowMs,previous?.publishedAtMs??0);
 const retired=previous?[...previous.retired.filter(row=>row.generation!==generation&&row.generation!==previous.generation),{generation:previous.generation,atMs:at}]:[];
 const kept=retired.sort((left,right)=>left.atMs-right.atMs||Buffer.compare(Buffer.from(left.generation),Buffer.from(right.generation))).slice(-protocol.pointer.maximumRetired);
 return sealPointer({version:1,purpose:"dependency-generation-pointer",scope,generation,epoch:(previous?.epoch??0)+1,publishedAtMs:at,bytes,retired:Object.freeze(kept.map(row=>Object.freeze({...row})))});
}
/** 🔄️ Seals the pointer that re-affirms the generation `previous` already publishes: its inputs were touched (a checkout, a merge, a formatter) without their bytes changing and the receipt was verified against them again, so the publication moves to `nowMs` while the generation, the epoch and the retirements stay; the clock never moves backwards and a pointer that is already as new is returned unchanged. A pointer older than the newest input is what `repo doctor` reports as `dependencies.inputs-newer`.
 * @see ./🧪️tests/🟦️.ts */
export function restampConcurrentPointerV1(previous:ConcurrentPointerV1,nowMs:number):ConcurrentPointerV1{
 if(!Number.isSafeInteger(nowMs)||nowMs<0)throw Error("Complete clock required");
 if(nowMs<=previous.publishedAtMs)return previous;
 const{sha256:_sealed,...body}=previous;
 return sealPointer({...body,publishedAtMs:nowMs});
}
/** 🔓️ Admits only a bounded, schema-valid, correctly sealed pointer. */
export function parseConcurrentPointerV1(bytes:Uint8Array):ConcurrentPointerV1{
 if(bytes.length>protocol.pointer.maximumBytes)throw Error("Bounded dependency pointer required");
 const value=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(bytes))as ConcurrentPointerV1&Record<string,unknown>,errors=pointerSchema.validate(value);
 if(errors.length)throw Error("Closed dependency pointer required",{cause:errors.slice(0,4)});
 const{sha256,...body}=value;
 if(generationSha256V1(generationCanonicalJsonV1(body))!==sha256)throw Error("Sealed dependency pointer required");
 return Object.freeze(value);
}
/** 💾️ Encodes one pointer as the exact bytes a publisher replaces atomically. */
export const encodeConcurrentPointerV1=(pointer:ConcurrentPointerV1):Buffer=>Buffer.from(JSON.stringify(pointer)+"\n");

/** 🗂️ Is one unreferenced physical generation directory with the time it last changed. */
export type ConcurrentRowV1=Readonly<{name:string;modifiedAtMs:number}>;
/** 🧹️ Is what a collector removes now and what it keeps with the reason. */
export type ConcurrentCollectionV1=Readonly<{collect:readonly string[];keep:readonly Readonly<{name:string;reason:"grace"|"rollback"}>[]}>;
/** ⏳️ Decides which unreferenced generations may be removed: a generation is kept for the grace period after it stopped being current (for the rollback period when it is the newest retired one of its scope), both shrink to the pressure grace while the image is nearly full or cannot hold the generation about to be built, and pinned generations are left to the caller's exclusive pin attempt. */
export function concurrentCollectionV1(input:Readonly<{rows:readonly ConcurrentRowV1[];pointers:readonly ConcurrentPointerV1[];nowMs:number;freeFraction:number;freeBytes?:number;neededBytes?:number}>):ConcurrentCollectionV1{
 const policy=protocol.retention,pressure=input.freeFraction<policy.pressureFreeFraction||(input.neededBytes!==undefined&&input.freeBytes!==undefined&&input.freeBytes<input.neededBytes),retiredAt=new Map<string,number>(),rollback=new Set<string>();
 for(const pointer of input.pointers){
  for(const row of pointer.retired)retiredAt.set(row.generation.slice(0,20),Math.max(retiredAt.get(row.generation.slice(0,20))??0,row.atMs));
  const newest=[...pointer.retired].sort((left,right)=>right.atMs-left.atMs)[0];
  if(newest)rollback.add(newest.generation.slice(0,20));
 }
 const rows=input.rows.map(row=>{const since=retiredAt.get(row.name)??row.modifiedAtMs,age=Math.max(0,input.nowMs-since),isRollback=rollback.has(row.name),needed=pressure?policy.pressureGraceMilliseconds:isRollback?Math.max(policy.graceMilliseconds,policy.rollbackMilliseconds):policy.graceMilliseconds;return{name:row.name,since,age,needed,isRollback};}).sort((left,right)=>left.since-right.since||Buffer.compare(Buffer.from(left.name),Buffer.from(right.name)));
 const due=rows.filter(row=>row.age>=row.needed),collect=due.slice(0,policy.maximumCollectedPerRun).map(row=>row.name),keep=rows.filter(row=>row.age<row.needed).map(row=>Object.freeze({name:row.name,reason:row.isRollback?"rollback" as const:"grace" as const}));
 return Object.freeze({collect:Object.freeze(collect),keep:Object.freeze(keep)});
}

type ConcurrentRetentionReasonV1 = "current" | "consumer" | "provider" | "binding" | "reader" | "unreferenced";
export type ConcurrentRetentionRowV1 = Readonly<{
 name: string;
 reason: ConcurrentRetentionReasonV1;
 holders: readonly string[];
}>;

/** Identifies the first retention reason for each generation. */
export function concurrentRetentionV1(input: Readonly<{
 names: readonly string[];
 current: readonly string[];
 consumers: readonly Readonly<{ id: string; keys: readonly string[] }>[];
 bound: readonly string[];
 live: readonly string[];
 readers: Readonly<Record<string, readonly string[]>>;
}>): readonly ConcurrentRetentionRowV1[] {
 const current = new Set(input.current);
 const bound = new Set(input.bound);
 const live = new Set(input.live);
 const owners = new Map<string, string[]>();
 for (const consumer of input.consumers) {
  for (const name of new Set(consumer.keys)) {
   const holders = owners.get(name);
   if (holders) holders.push(consumer.id);
   else owners.set(name, [consumer.id]);
  }
 }
 const row = (name: string, reason: ConcurrentRetentionReasonV1, holders: readonly string[] = []): ConcurrentRetentionRowV1 =>
  Object.freeze({name, reason, holders: Object.freeze([...holders].sort())});
 return Object.freeze([...input.names].sort().map(name => {
  if (current.has(name)) return row(name, "current");
  const consumers = owners.get(name);
  if (consumers?.length) return row(name, "consumer", consumers);
  if (bound.has(name)) return row(name, "provider");
  if (live.has(name) || live.has(".x" + name)) return row(name, "binding");
  const readers = input.readers[name];
  if (readers?.length) return row(name, "reader", readers);
  return row(name, "unreferenced");
 }));
}

/** Counts each reason and lists a bounded sample of held generations. */
export function concurrentRetentionSummaryV1(
 rows: readonly ConcurrentRetentionRowV1[],
 maximumRows = protocol.admission.growth.maximumRetainedRows,
): string {
 const counts = new Map<ConcurrentRetentionReasonV1, number>();
 const held: string[] = [];
 for (const row of rows) {
  counts.set(row.reason, (counts.get(row.reason) ?? 0) + 1);
  if (row.reason === "unreferenced" || held.length >= maximumRows) continue;
  const holders = row.holders.length ? "[" + row.holders.join(",") + "]" : "";
  held.push(row.name + "=" + row.reason + holders);
 }
 const summary = [...counts.keys()].sort().map(reason => reason + " " + counts.get(reason)).join(", ");
 return held.length ? summary + "; " + held.join(" ") : summary;
}

/** 🫙️ Names the retention capsule a lock leaves for an unready generation it moved aside: a dot, `p` and eight hex digits. */
export const concurrentUnreadyCapsulePatternV1=/^\.p[a-f0-9]{8}$/u;
/** 🗑️ Decides whether one retention capsule of an unready generation is garbage: exactly its three records, an intent and receipt that name each other, a generation that is not current, and a payload that never became ready. An unready generation is rebuilt from its inputs, so no reader can need it. */
export function concurrentUnreadyCapsuleRetirableV1(input:Readonly<{container:string;name:string;roster:readonly string[];intent:unknown;receipt:unknown;current:ReadonlySet<string>;payloadReady:boolean}>):boolean{
 const object=(value:unknown):value is Readonly<Record<string,unknown>>=>typeof value==="object"&&value!==null&&!Array.isArray(value);
 if(!concurrentUnreadyCapsulePatternV1.test(input.name)||input.payloadReady||JSON.stringify([...input.roster].sort())!==JSON.stringify(["i","p","r"])||!object(input.intent)||!object(input.receipt))return false;
 const generation=input.intent.generation;
 if(input.intent.purpose!=="retain-current-unready-dependency-generation"||input.intent.readyAbsent!==true||typeof generation!=="string"||!/^[a-f0-9]{64}$/u.test(generation))return false;
 const prefix=generation.slice(0,20);
 return !input.current.has(prefix)&&input.receipt.capsule===input.name&&input.receipt.name===prefix&&typeof input.intent.directory==="string"&&input.intent.directory===join(input.container,prefix);
}
/** ⏱️ Is what one waiting round does: whether the waiter has waited too long, asks whether the work became unnecessary and reports progress. */
export type ConcurrentWaitStepV1=Readonly<{expired:boolean;recheck:boolean;progress:boolean}>;
/** 🔁️ Schedules a politely waiting acquisition: it probes the lease every round, rechecks readiness every few seconds and reports progress on its own cadence. */
export function concurrentWaitStepV1(state:Readonly<{elapsedMs:number;sinceRecheckMs:number;sinceProgressMs:number;canRecheck:boolean;maximumMs:number}>):ConcurrentWaitStepV1{
 const wait=protocol.wait;
 return Object.freeze({expired:state.elapsedMs>=state.maximumMs,recheck:state.canRecheck&&state.sinceRecheckMs>=wait.recheckMilliseconds,progress:state.sinceProgressMs>=wait.progressMilliseconds});
}

/** 🧟️ Is why a holder that is still alive counts as stuck: it has not renewed its registration for the declared bound, or it renews it but moved no progress (no output, no CPU of its tree) for the declared bound. */
export type ConcurrentHolderVerdictV1="silent"|"no-progress";
/** 🔎️ Judges one live holder by the schema-owned bounds alone: a holder that keeps renewing its registration and moves progress is never stuck however long it holds, so the long wait limit stays for it; a pid that is gone or reused is not judged here, the registry look removes it.
 * @see ./🧪️tests/holder-stuck.test.ts */
export function concurrentHolderVerdictV1(holder:Readonly<{silentMs:number;progressSilentMs?:number}>,bound:Readonly<{silentMilliseconds:number;holderSilentMilliseconds:number;holderNoProgressMilliseconds:number}>=protocol.wait):ConcurrentHolderVerdictV1|null{
 if(holder.silentMs>=bound.holderSilentMilliseconds)return"silent";
 return holder.progressSilentMs!==undefined&&holder.progressSilentMs>=bound.holderNoProgressMilliseconds&&holder.silentMs>=bound.silentMilliseconds?"no-progress":null;
}

/** ⏲️ Is the closed breach of the lock bound: the run lasted too long, or no progress line moved for too long. */
export type ConcurrentLockBreachV1="wall-time"|"no-progress";
/** 🧮️ Judges one moment of a `dependencies lock` run against the schema-owned bound: the wall time since its start first, then the time since its last moved progress line (CPU time is never progress, because a run that spins is exactly what the bound ends).
 * @see ./🧪️tests/⏲️lock-bound/🟦️.ts */
export function concurrentLockBreachV1(state:Readonly<{startedMs:number;progressMs:number;nowMs:number}>,bound:Readonly<{maximumMilliseconds:number;noProgressMilliseconds:number}>=protocol.lock):ConcurrentLockBreachV1|null{
 if(state.nowMs-state.startedMs>=bound.maximumMilliseconds)return"wall-time";
 return state.nowMs-Math.max(state.progressMs,state.startedMs)>=bound.noProgressMilliseconds?"no-progress":null;
}
/** 🔌️ What bounding a lock run touches: the clock, the stream of moved progress lines, a repeating timer and a pause, replaceable by a law that never sleeps. */
export type ConcurrentLockBoundPortsV1=Readonly<{now:()=>number;tap:(listener:(nowMs:number)=>void)=>()=>void;every:(milliseconds:number,tick:()=>void)=>()=>void;sleep:(milliseconds:number)=>Promise<void>}>;
/** 🛑️ Runs a lock under its bound: on a breach it calls `abort` with the bilingual refusal (so the run unwinds and its leases are released by their owners), gives the run the declared grace to settle, then fails with that refusal; a run that ends first is returned untouched. The report runs once on a breach. */
export async function boundConcurrentLockV1<T>(run:()=>Promise<T>,abort:(reason:Error)=>void,ports:ConcurrentLockBoundPortsV1,report?:(breach:Readonly<{breach:ConcurrentLockBreachV1;seconds:number;limitSeconds:number;message:string}>)=>void):Promise<T>{
 const policy=protocol.lock,startedMs=ports.now();let progressMs=startedMs,breached:Error|undefined,fail:((error:Error)=>void)|undefined;
 const stopTap=ports.tap(at=>{progressMs=at;}),guard=new Promise<never>((_,reject)=>{fail=reject;});
 const stopTimer=ports.every(policy.pollMilliseconds,()=>{
  if(breached!==undefined)return;
  const nowMs=ports.now(),breach=concurrentLockBreachV1({startedMs,progressMs,nowMs},policy);
  if(breach===null)return;
  const seconds=Math.round((breach==="wall-time"?nowMs-startedMs:nowMs-Math.max(progressMs,startedMs))/1000),limitSeconds=Math.round((breach==="wall-time"?policy.maximumMilliseconds:policy.noProgressMilliseconds)/1000),name=breach==="wall-time"?"lockWallTime":"lockNoProgress",message=["en","de"].map(language=>concurrentTextV1(language,name,{seconds,limit:limitSeconds})).join(" | ");
  breached=Error(message);report?.({breach,seconds,limitSeconds,message});abort(breached);fail!(breached);
 });
 const work=run();
 try{return await Promise.race([work,guard]);}
 catch(error){
  if(breached!==undefined){await Promise.race([work.then(()=>undefined,()=>undefined),ports.sleep(policy.abortGraceMilliseconds)]);throw breached;}
  throw error;
 }finally{stopTap();stopTimer();}
}
/** 🗣️ Renders one closed message in an explicit language; there is no hidden default language. */
export function concurrentTextV1(language:string,name:string,values:Readonly<Record<string,string|number>>={}):string{
 const table=texts[language],template=table?.[name];
 if(!table||typeof template!=="string")throw Error("Declared language and message required");
 return Object.entries(values).reduce((text,[key,value])=>text.replaceAll("{"+key+"}",String(value)),template);
}
/** 📣️ Is one language-neutral concurrency event. */
/** 🪪️ Is one process the lease registry names as holder of a dependency lease: who, since when, how long it has not renewed its registration, in which mode. */
export type ConcurrentHolderV1=Readonly<{pid:number;command:string;sinceMs:number;silentMs:number;progressSilentMs?:number;mode:"shared"|"exclusive"}>;
export type ConcurrentEventV1=Readonly<{version:1;purpose:"dependency-concurrency-event";event:(typeof protocol.events)[number];resource?:ConcurrentLeaseKindV1;elapsedMs?:number;scope?:string;generation?:string;epoch?:number;count?:number;neededBytes?:number;freeBytes?:number;capacityBytes?:number;toBytes?:number;reason?:string;limitMs?:number;holder?:ConcurrentHolderV1}>;
/** 📗️ Admits only a schema-valid event. */
export function concurrentEventV1(body:Omit<ConcurrentEventV1,"version"|"purpose">):ConcurrentEventV1{
 const value={version:1 as const,purpose:"dependency-concurrency-event" as const,...body},errors=eventSchema.validate(value);
 if(errors.length)throw Error("Closed dependency concurrency event required",{cause:errors.slice(0,4)});
 return Object.freeze(value);
}
/** 🧮️ Is the admission verdict for building one more generation: how many bytes it needs and whether the free space holds them. */
export type ConcurrentAdmissionV1=Readonly<{neededBytes:number;requiredBytes:number;freeBytes:number;admitted:boolean}>;
/** 🛂️ Admits one more generation of `scope` only when the free bytes hold its expected size plus the declared margin; the expectation is the size recorded when the scope was last published, else the largest recorded size, else the declared default. */
export function concurrentAdmissionV1(input:Readonly<{scope:string;pointers:readonly ConcurrentPointerV1[];freeBytes:number}>):ConcurrentAdmissionV1{
 const policy=protocol.admission,own=input.pointers.find(pointer=>pointer.scope===input.scope)?.bytes??0,largest=input.pointers.reduce((size,pointer)=>Math.max(size,pointer.bytes),0),neededBytes=own>0?own:largest>0?largest:policy.defaultGenerationBytes,requiredBytes=Math.ceil(neededBytes*policy.marginPercent/100);
 if(!Number.isSafeInteger(input.freeBytes)||input.freeBytes<0)throw Error("Measured free bytes required");
 return Object.freeze({neededBytes,requiredBytes,freeBytes:input.freeBytes,admitted:input.freeBytes>=requiredBytes});
}

/** 📈️ Plans whole dependency-image growth steps without crossing the declared ceiling or host floor. */
export function concurrentGrowthV1(input:Readonly<{capacityBytes:number;freeBytes:number;requiredBytes:number;hostFreeBytes:number;hostFloorBytes:number}>,policy:Readonly<{stepBytes:number;maximumBytes:number;alignBytes:number}>=protocol.admission.growth):Readonly<{kind:"none";reason:"not-needed"|"maximum"|"host-floor"}|{kind:"grow";fromBytes:number;toBytes:number;addedBytes:number}>{
 for(const value of Object.values(input))if(!Number.isSafeInteger(value)||value<0)throw Error("Whole nonnegative byte measurements required");
 for(const value of Object.values(policy))if(!Number.isSafeInteger(value)||value<=0)throw Error("Positive whole byte growth policy required");
 const deficit=BigInt(input.requiredBytes)-BigInt(input.freeBytes);if(deficit<=0n)return Object.freeze({kind:"none",reason:"not-needed"});
 const step=BigInt(policy.stepBytes),align=BigInt(policy.alignBytes),capacity=BigInt(input.capacityBytes),ceiling=BigInt(policy.maximumBytes)/align*align;
 const requested=capacity+(deficit+step-1n)/step*step,to=requested<ceiling?requested:ceiling,added=to-capacity;
 if(added<=0n||added<deficit)return Object.freeze({kind:"none",reason:"maximum"});
 if(BigInt(input.hostFreeBytes)-added<BigInt(input.hostFloorBytes))return Object.freeze({kind:"none",reason:"host-floor"});
 return Object.freeze({kind:"grow",fromBytes:input.capacityBytes,toBytes:Number(to),addedBytes:Number(added)});
}

/** 🎭️ Is the closed set of machine roles that size the remote-execution work directory inside the dependencies volume (the cas roles: `worker`, `builder`, `cache-host`). */
export type ConcurrentRoleV1=keyof typeof protocol.budget.remoteExecution.slots;
/** 📐️ Is the physical size the install of the dependencies partition must hold after its nested areas (the remote-execution work directory is one, see `concurrentWorkDirectoryBytesV1`): the package cache, the python runtime, scratch space and the installed generation of every scope plus the generations being built, with headroom; a linking install backend shares data with the cache, a copying one does not. */
export function concurrentRequiredImageBytesV1(sharing:boolean):number{
 const budget=protocol.budget,generation=sharing?budget.physicalGenerationBytes:budget.copiedGenerationBytes;
 return Math.ceil((budget.packageCacheBytes+budget.pythonBytes+budget.tmpReserveBytes+(budget.scopes+budget.buildingGenerations)*generation)*(100+budget.headroomPercent)/100);
}
/** 🏭️ Is the size the remote-execution work directory needs inside the dependencies volume for one machine role: its reserve plus one action for every slot, so a worker always holds all its slots (the ledger declares the worker role's value as the byte budget of its nested area). */
export function concurrentWorkDirectoryBytesV1(role:ConcurrentRoleV1="worker"):number{
 const rule=protocol.budget.remoteExecution,slots=rule.slots[role];
 if(slots===undefined)throw refuseCachingV1("invalid","bootstrap.declared-machine-role-required");
 return rule.reserveBytes+slots*rule.perActionBytes;
}
/** 🧽️ Names the scratch directories no process has touched for the stale period (shortened under pressure), judged by name and modification time alone. */
export function concurrentStaleTemporariesV1(rows:readonly ConcurrentRowV1[],nowMs:number,pressure:boolean):readonly string[]{
 const policy=protocol.temporaries,pattern=new RegExp(policy.namePattern,"u"),limit=pressure?policy.pressureStaleMilliseconds:policy.staleMilliseconds;
 return Object.freeze(rows.filter(row=>pattern.test(row.name)&&nowMs-row.modifiedAtMs>=limit).map(row=>row.name).sort((left,right)=>Buffer.compare(Buffer.from(left),Buffer.from(right))));
}

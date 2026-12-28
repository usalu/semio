import type {HOST_POLICY_V1} from "../../📨️protocol/🎚️policy/🟨️.mjs";
import type {HostEndpointsV1} from "../../📨️protocol/📍️endpoint/🏠️host/🟨️.mjs";
import type {PlanTaskV1} from "../../🏛️service/🌐️host/🟨️.mjs";
type Environment=Readonly<Record<string,string|undefined>>;
export interface HostProgressV1{phase:string;done:number;total:number;message:Record<string,string>}
export type HostStartupTimeoutV1=Readonly<{mode:"live-ceiling"|"log-silence"|"phase-stall";elapsedMilliseconds:number;limitMilliseconds:number;phase:string|null;pid:number|null;seen:number;candidates:readonly Readonly<{tag:string;log:string}>[]}>;
export class HostUnavailableErrorV1 extends Error{constructor(reason:string,message?:string,startup?:HostStartupTimeoutV1);readonly reason:string;readonly missing?:boolean;readonly startup?:HostStartupTimeoutV1;notice(language:string):string;}
export const PLAN_KEY_WAIT_V1:Readonly<{maximum:number;milliseconds:number}>;
export const HOST_LOST_START_RESTARTS_V1:Readonly<{maximum:number;milliseconds:number}>;
export const HOST_STALL_START_RESTARTS_V1:Readonly<{maximum:number;milliseconds:number}>;
export function planKeyRetryV1(error:unknown,waited:number):boolean;
export class PlanRefusedErrorV1 extends Error{constructor(frame:Readonly<{t?:string;code:string;fields?:Readonly<Record<string,string>>;retry:string;message:Readonly<Record<string,string>>}>);readonly code:string;readonly fields?:Readonly<Record<string,string>>;readonly retry:string;readonly message_:Readonly<Record<string,string>>}
export function connectHostV1(options:{stallLoad?:import("./⚖️stall-load/🟨️.mjs").StallLoadPolicyV1;implementation:string;loadPerCore?:()=>number;treeCpu?:(pid:number,options:{platform:string})=>Promise<number|null>|number|null;identify?:()=>string|Promise<string>;environment?:Environment;platform?:string;spawnService?:(request:{runtime:HostEndpointsV1;implementation:string;environment:Environment})=>unknown;signal?:AbortSignal;onProgress?:(frame:HostProgressV1)=>void;languages?:readonly string[];policy?:Readonly<Partial<typeof HOST_POLICY_V1>>;ignorePids?:readonly number[];fallback?:boolean;equivalent?:(implementation:string)=>boolean|Promise<boolean>;probe?:typeof probeServiceV1;live?:typeof liveServicesV1;root?:string;confirm?:(candidate:{implementation:string;runtime:HostEndpointsV1;started:boolean})=>void|Promise<void>}):Promise<{socket:import("node:net").Socket;runtime:HostEndpointsV1;started:boolean;implementation?:string;fallback?:boolean;equivalent?:boolean}>;
export interface PlanResultV1{reply:{t:"plan-reply";slice?:{hash:string;size:number};revision:string;manifest?:string;pin?:{version:1;revision:string;holder:string;expiresMs:number};plan:{tasks:readonly PlanTaskV1[]}|{ref:{hash:string;size:number}};progress:readonly {phase:string;ms:number}[];cacheHits:number};welcome:{service:{pid:number;instance?:string}};runtime:HostEndpointsV1;plan:{tasks:readonly PlanTaskV1[]}}
/** 🔁️ The bounds of the update of a snapshot that lacks a module the working tree has. */
export const SNAPSHOT_REFRESH_V1:Readonly<{maximum:number;settleMilliseconds:number}>;
export function snapshotRetryAllowedV1(snapshot:unknown,targets:readonly string[],batch:string|undefined,refreshes:number,maximum:number):boolean;
/** 🔁️ Says which module, waits the settle, updates the snapshot and returns the one to read again; throws the refusal when none can be updated. */
export function refreshStaleSnapshotV1(options:{error:PlanRefusedErrorV1;count:number;refresh:(signal?:AbortSignal)=>Promise<Readonly<{digest:string;root:string}>|undefined>;onProgress:(detail:unknown)=>void;signal?:AbortSignal;policy?:Readonly<{maximum:number;settleMilliseconds:number}>}):Promise<Readonly<{digest:string;root:string}>>;
export function requestPlanV1(options:{loadPerCore?:()=>number;treeCpu?:(pid:number,options:{platform:string})=>Promise<number|null>|number|null;refreshSnapshot?:(signal?:AbortSignal)=>Promise<Readonly<{digest:string;root:string}>|undefined>;snapshotRefresh?:Readonly<{maximum:number;settleMilliseconds:number}>;root:string;implementation:string;identify?:()=>string|Promise<string>;settled?:()=>string|undefined|Promise<string|undefined>;equivalent?:(implementation:string)=>boolean|Promise<boolean>;probe?:typeof probeServiceV1;targets:readonly string[];agent:string;priority?:number;revision?:string;parent?:string;dirty?:{paths:readonly string[];overflow?:boolean;cursor?:string};arguments?:readonly string[];tool?:string;graphPolicy?:"fresh"|"current";batch?:string;language:"en"|"de";signal?:AbortSignal;onProgress?:(frame:HostProgressV1)=>void;environment?:Environment;platform?:string;spawnService?:Parameters<typeof connectHostV1>[0]["spawnService"];ignorePids?:readonly number[];attempts?:number;deadlineMs?:number;silenceMilliseconds?:number;lostStarts?:Readonly<{maximum:number;milliseconds:number}>;stallStarts?:Readonly<{maximum:number;milliseconds:number}>;hostPolicy?:Readonly<Record<string,number>>}):Promise<PlanResultV1>;
export function resolvePlanV1(reply:PlanResultV1["reply"],runtime:HostEndpointsV1):{tasks:readonly PlanTaskV1[]};
/** 🧭 The running services of this checkout other than the ones the client waits for, newest first, each a ready `{implementation,runtime}` candidate; a damaged or foreign descriptor is no row.
 * @see ./🧬️schema/🔣️.json */
export function liveServicesV1(input:{runtime:HostEndpointsV1;skip?:readonly string[];lives?:(pid:number)=>boolean}):{implementation:string;pid:number;startedAt:number;runtime:HostEndpointsV1}[];
/** 🩺️ What a running host service answers about itself: identity, memory, the workspaces it holds, plan counters and its queue. */
export type HostStatusV1=Readonly<{t:"service-status";id:number;pid:number;instance:string;implementation:string;startedAt:number;identity?:Readonly<Record<string,unknown>&{tag:string;directory:string;endpoint:string;log:string}>;owner:Readonly<{route:string;pid:number}&Record<string,unknown>>;rssMb:number;indexBytes:number;indexes:number;workspaces:Readonly<{id:string;root:string;indexKey:string;indexBytes:number;lastUsedAt:number;plans:number}>[];memory:Readonly<{rssMb:number;hwmMb?:number;heapMb:number;extraMb:number;objectCount:number;objectTypes:Readonly<{type:string;count:number}>[];caches:Readonly<Record<string,unknown>>[];workers:unknown[]}>;plans:Readonly<{total:number;hits:number;computed:number;lastMilliseconds:number;totalMilliseconds:number;captureFiles:number;captureProbes:number;unstaged:number;budgetRefusals:number;load?:unknown}>;clients:number;queue:number;inFlight:number;reload?:unknown;sliceWorkers?:Readonly<{pid:number;startedAt:number;phase:string;done?:number;total?:number;inference?:Readonly<Record<string,unknown>>}>[]}>;
/** 🔬 Whether a progress frame of the service reports original work and not only that the service keeps the plan. */
export function originalWorkV1(message:{phase:string;observed?:boolean}):boolean;
export function requestHostStatusV1(options:{implementation:string;root?:string;execution?:string|null;environment?:Environment;platform?:string;signal?:AbortSignal;timeoutMilliseconds?:number}):Promise<HostStatusV1|undefined>;

export function holdHostV1(options:{implementation:string;root?:string;environment?:Environment;platform?:string;agent?:string}):Promise<()=>Promise<void>>;
export function retireHostServiceV1(options:{implementation:string;root?:string;execution?:string|null;environment?:Environment;platform?:string;signal?:AbortSignal;timeoutMilliseconds?:number;only?:number;status?:(options:Parameters<typeof requestHostStatusV1>[0])=>Promise<{pid:number}|undefined>;kill?:(pid:number,signal:string)=>unknown;pause?:(milliseconds:number,signal?:AbortSignal)=>Promise<void>}):Promise<{pid:number|undefined;retired:boolean}>;
export function withRestartOwnerV1<T>(options:{implementation:string;root?:string;environment?:Environment;platform?:string;signal?:AbortSignal;policy?:Readonly<Record<string,number>>},owned:()=>Promise<T>,joined:()=>Promise<T>):Promise<T>;
export function lastAccessDenialV1(options:{implementation:string;root?:string;environment?:Environment;platform?:string;since?:number}):{event:"exit";reason:"access-denied";pid?:number;route?:"launchd"|"direct"|"foreground";root?:string;place?:string;folder?:string;at:number}|undefined;

/** 🌐 A text of the start wait in the requested languages. */
export function waitMessagesV1(key:"moved"|"ceiling"|"live"|"silence"|"candidates"|"equivalent"|"fallback",fields:Readonly<Record<string,string|number>>,languages:readonly string[]):Record<string,string>;

export function planKeyActionV1(error: unknown, waited: number, restarted: boolean): "wait"|"restart"|"fail";
/** 🩺 What a quiet plan connection says about the service process: it answered, is starved or is dead. */
export function probeServiceV1(options:{runtime:HostEndpointsV1;implementation:string;agent:string;workspace:string;servicePid?:number;milliseconds?:number}):Promise<"answered"|"starved"|"dead">;

/** 🧯 The explanation and log pointer of a lost-service message, the explanation cut to the startup diagnostic limit. */
export function lostCauseV1(message: string): string;
export function createStartProgressV1(path: string, from: number): () => boolean;

/** 🛂️ Whether a host plan may fall back to an older implementation: not for a fresh graph policy and not when the command inherited a candidate door digest. */
export function hostPlanAllowsFallbackV1(graphPolicy: string | undefined, environment: Readonly<Record<string, string | undefined>>): boolean;

import type {ChildProcess} from "node:child_process";
export type GraphFarmRuntimeRowV1={readonly ramFactor:number;readonly heap?:{readonly variable:string;readonly prefix?:string;readonly unit:"bytes"|"megabytes"};readonly environment:Readonly<Record<string,string>>};
export type GraphFarmPolicyV1=Readonly<Omit<typeof import("./🧬️schema/🔣️.json")["$defs"]["Policy"]["const"],"runtime"|"languages">&{languages:readonly string[];runtime:Readonly<Record<string,GraphFarmRuntimeRowV1>>}>;
export type GraphFarmEnvironmentV1=Readonly<Record<string,string|undefined>>;
export const QUEUE_DEADLINE_LOST_V1:"queue deadline";
export const GRAPH_FARM_POLICY_V1:GraphFarmPolicyV1;
export const GRAPH_FARM_MESSAGES_V1:Readonly<Record<string,Readonly<Record<string,string>>>>;
export function selectGraphFarmLanguagesV1(environment:GraphFarmEnvironmentV1):string[];
export function renderGraphFarmMessagesV1(key:string,fields:Readonly<Record<string,string|number>>,environment:GraphFarmEnvironmentV1):string[];
/** 🏦️ Workers a background process plans from its grant: Infinity for a foreground process or one without a live grant. */
export function backgroundGrantWorkersV1(environment:GraphFarmEnvironmentV1,policy?:GraphFarmPolicyV1):number;
export function planGraphFarmV1(options:{projects:number;environment?:GraphFarmEnvironmentV1;cores:number;policy?:GraphFarmPolicyV1;maximumWorkers?:number;minimumWorkers?:number}):{workers:number;reason:string};
export function graphFarmRuntimeEnvironmentV1(runtime:string,workerMegabytes:number,policy?:GraphFarmPolicyV1):Record<string,string>;
export function awaitGrowingV1(promises:Promise<unknown>[]):Promise<void>;
export function graphFarmRuntimeV1():string;
/** 🧹️ Creates a private farm directory of this process named with its process id; the first call per directory removes the farm directories of processes that are gone. */
export function createFarmTemporaryDirectoryV1(kind:"staging"|"image"|"session",options?:{directory?:string;alive?:(pid:number)=>boolean;policy?:GraphFarmPolicyV1}):string;
/** 🫀️ Whether a process id still names a process (only "no such process" counts as gone). */
export function farmProcessAliveV1(pid:number):boolean;
export interface GraphFarmOutcomeV1{readonly reply?:unknown;readonly slot?:number;readonly generation?:number;readonly failure?:{readonly name:string;readonly message:string;readonly code:string|null};readonly lost?:string;readonly footprintMegabytes?:number;readonly overrun?:{readonly project?:string;readonly megabytes:number;readonly capMegabytes:number}}
export interface GraphFarmStatsV1{readonly workers:number;readonly jobs:number;readonly replies:number;readonly failures:number;readonly lost:number;readonly recycled:number;readonly capped:number;readonly escalated:number;readonly overruns:number;readonly peakFootprintMegabytes:number;readonly started:number;readonly peakRssMegabytes:number;readonly queuedMilliseconds:number;readonly workedMilliseconds:number;readonly bootMilliseconds:number;readonly restarts:number;readonly disabled?:string}
export interface GraphFarmV1{readonly width:number;readonly ready:Promise<boolean>;readonly idle:boolean;readonly usable:boolean;readonly pending:number;readonly snapshot:Readonly<{busy:number;idle:number;starting:number;empty:number;settling:number;retiring:number;refused:number;queued:number;alone:boolean;restarts:number}>;refer(on:boolean):void;stats():GraphFarmStatsV1;run(payload:unknown,options?:{signal?:AbortSignal}):Promise<GraphFarmOutcomeV1>;close():Promise<void>}
export function farmCapClassesV1(capMegabytes:number,aloneCapMegabytes:number,policy?:GraphFarmPolicyV1):readonly number[];
export function farmCapClassOfV1(megabytes:number,classes:readonly number[],policy?:GraphFarmPolicyV1):number|undefined;
export function createFarmV1(options:{entry:string;service:string;session:unknown;workers:number;megabytes:number;environment?:GraphFarmEnvironmentV1;signal?:AbortSignal;policy?:GraphFarmPolicyV1;accept?(identity:unknown):boolean;report?(event:string,fields:Readonly<Record<string,string|number>>):void;retired?(slot:number,generation:number):unknown;spawnProcess?:(command:string,args:readonly string[],options:Readonly<Record<string,unknown>>)=>ChildProcess;runtime?:string;command?:string;commandArguments?:readonly string[];auxiliaryFile?:string;hold?:()=>boolean;width?:()=>number;footprintOf?:(pid:number)=>Promise<number|undefined>|number|undefined;capMegabytes?:number;aloneCapMegabytes?:number;limitMegabytes?:number;speed?:number;cpuOf?:(pid:number,options:Readonly<{signal:AbortSignal}>)=>Promise<number|undefined>|number|undefined;liveness?:{readonly livenessMilliseconds:number;readonly livenessCpuMilliseconds:number}}):GraphFarmV1;
export interface GraphFarmPoolV1{readonly source:"own"|"host";readonly workers:number;readonly megabytes:number}
export function ownGrantPoolV1(environment:GraphFarmEnvironmentV1,policy?:GraphFarmPolicyV1):GraphFarmPoolV1|undefined;
export function grantedPoolV1(granted:{readonly jobs:number;readonly megabytes:number}|undefined,policy?:GraphFarmPolicyV1):GraphFarmPoolV1|undefined;
export function choosePoolV1(pools:readonly {readonly ready:boolean;readonly usable:boolean;readonly idle:boolean;readonly pending:number;readonly width:number}[]):number;
export type GraphFarmRecycleReasonV1="memory"|"projects";
export function recycleReasonV1(worker:{readonly heldMegabytes:number;readonly baselineMegabytes:number;readonly jobs:number;readonly megabytes:number},policy?:GraphFarmPolicyV1):GraphFarmRecycleReasonV1|undefined;
/** 🚨️ The typed refusal of a project that passed the footprint cap of a worker process even when it ran alone; its message is the bilingual line of the farm texts. */
export class GraphFarmOverrunErrorV1 extends Error{readonly code:"graph.farm-overrun";readonly project:string;readonly megabytes:number;readonly capMegabytes:number;constructor(fields:{project:string;megabytes:number;capMegabytes:number},environment?:GraphFarmEnvironmentV1)}
/** ⏱️ The expected cost of a farm job in milliseconds. */
export function farmJobExpectedMillisecondsV1(payload:Readonly<Record<string,unknown>>,policy?:GraphFarmPolicyV1):number;
/** 🥇 The queued jobs, shortest expected first with aging. */
export function farmQueueOrderV1<T extends{readonly expected:number;readonly queued:number;readonly front?:boolean}>(jobs:readonly T[],now:number,policy?:GraphFarmPolicyV1):T[];

/** 🎚️ The operating system priority before and after a farm child was asked for its wanted priority. */
export type FarmChildPriorityV1=Readonly<{before:number|undefined;after:number|undefined;raised:boolean;inherited:boolean}>;
export function claimFarmChildPriorityV1(pid: number|undefined, ports?: Readonly<{get?:(pid:number)=>number;set?:(pid:number,priority:number)=>void}>, wanted?: number): FarmChildPriorityV1;
/** 🏊️ The pool state the owner retires: workers, megabytes, readiness, running work and the farm with its release. */
export interface OwnedGraphPoolV1{readonly workers:number;readonly megabytes:number;ready:boolean;readonly work:Iterable<Promise<unknown>>;readonly farm:Readonly<{close():Promise<unknown>|unknown}>;release():void}
/** 🪢️ Stops future ownership admission, drains accepted work and its adoption, then releases a shrunken pool. */
export function retireOwnedGraphPoolV1(pool: OwnedGraphPoolV1, next?: Readonly<{workers:number;megabytes:number}>): Promise<boolean>;

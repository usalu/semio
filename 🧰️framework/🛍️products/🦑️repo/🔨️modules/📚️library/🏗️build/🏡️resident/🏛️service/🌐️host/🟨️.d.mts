import type {HostEndpointsV1} from "../../📨️protocol/📍️endpoint/🏠️host/🟨️.mjs";
import type {IndexPoolV1} from "./🧊️pool/🟨️.mjs";
export class HostRunningErrorV1 extends Error{readonly code:"running"}
export interface PlanTaskV1{id:string;dependsOn:readonly string[];cacheable:boolean;outputs:readonly string[];stale:boolean;key?:string|null}
export interface IndexHandleV1{readonly key:string;readonly value:unknown;readonly bytes:number;release():void}
/** 📶️ Supplies a slice observation. A heartbeat or cached replay sets observed to false. */
export type HostPlanProgressV1=(milliseconds:number,detail?:{phase?:string;done?:number;total?:number;running?:unknown;decision?:unknown;reservation?:unknown;leaseWait?:unknown;sliceReport?:string},observed?:boolean)=>void|Promise<unknown>;
export interface HostPlannerPortV1{
 identify?(request:{root:string;signal?:AbortSignal}):Promise<string|undefined>;
 load(request:{root:string;workspace?:string;signal?:AbortSignal}):Promise<{value:unknown;bytes:number}>;
 plan(request:{index:Readonly<{value:unknown;key?:string}>;targets:readonly string[];revision?:string;parent?:string;dirty?:{paths:readonly string[];overflow?:boolean;cursor?:string};cursor?:string;agent?:string;root?:string;workspace?:string;arguments?:readonly string[];tool?:string;graphPolicy?:"fresh"|"current";grant?:string;owner?:string;snapshot?:Readonly<{digest:string;root:string}>;batch?:string;signal?:AbortSignal;progress?:HostPlanProgressV1;wantsReport?:()=>boolean}):Promise<{slice?:{graph:unknown;generationPin?:string};revision:string;manifest?:string;pin?:{version:1;revision:string;holder:string;expiresMs:number};tasks:readonly PlanTaskV1[]}>;
}
export interface HostServiceCapacityPortV1{ready:Promise<unknown>;serve():Promise<boolean>;rebuild(signal?:AbortSignal):Promise<boolean>}
export function withServiceCapacityV1<T extends {plan:(input:any)=>Promise<unknown>}>(planner:T,capacity:HostServiceCapacityPortV1|undefined):T;
export function serviceCapacityCoordinatorV1(capacity:HostServiceCapacityPortV1):Readonly<{start():Promise<void>;plan(planner:{plan:(input:any)=>Promise<unknown>},input:{signal?:AbortSignal}|undefined):Promise<unknown>}>;
export function startServiceCapacityV1(capacity:HostServiceCapacityPortV1):Promise<void>;
export interface HostServiceOptionsV1{runtime:HostEndpointsV1;implementation:string;environment?:Record<string,string|undefined>;snapshotHeld?:(snapshot:unknown,liveRoot:string)=>boolean;access?:{root?:string;platform?:string;home?:string};ports:{planner:HostPlannerPortV1;serviceCapacity?:HostServiceCapacityPortV1;resident?:{rss?():number};standingClaim?:false|Omit<Parameters<typeof standingServiceClaimV1>[0],"pids">;workers?:{memory?():readonly Readonly<Record<string,unknown>>[];busy?():number;active?():number;handover?(error:Error):void};settle?:()=>unknown;admission?:{enter(lane:string,signal:AbortSignal,onPosition?:(position:number)=>void):Promise<()=>void>;readonly inFlight:number;readonly queued:number};cache?:{tick(signal:AbortSignal):Promise<unknown>};reload?:{identify(signal?:AbortSignal):Promise<import("../../🔄️reload/🟨️.mjs").HostIdentityV1>|import("../../🔄️reload/🟨️.mjs").HostIdentityV1;replace(request:{implementation:string;signal?:AbortSignal}):Promise<{started:boolean;reason?:string}>}};policy?:Record<string,unknown>;log?:(event:string,detail:string)=>void;now?:()=>number;requireCapability?:boolean;onExit?:(reason:string)=>void;relieveGraphImage?:(workspace:string,options:{signal?:AbortSignal})=>Promise<Readonly<{relieved:boolean}&Record<string,unknown>>>}
export interface HostServiceV1{readonly instance:string;readonly closed:Promise<string>;readonly pool:IndexPoolV1;readonly counters:Record<string,number>;start():Promise<{instance:string;endpoint:string}>;stop(reason?:string):Promise<void>;rootKey():Buffer;status():Record<string,unknown>;sweep():void;reload?:{tick(signal?:AbortSignal):Promise<void>;state():import("../../🔄️reload/🟨️.mjs").HostReloadStateV1}}
export function createHostServiceV1(options:HostServiceOptionsV1):HostServiceV1;
/** ⏲️ Whether the descriptor of a busy service is stamped again: its load changed, or it is busy and the heartbeat since the last stamp has passed. */
export function descriptorStampDueV1(input:{busy:number;lastBusy:number;lastTickAt:number;stampedAt:number;heartbeatMilliseconds:number}):boolean;
/** 🧹️ The descriptors `host-<tag>.json` of the runtime directory whose process lives; a descriptor of a gone process is removed here unless `keep` names it. */
export function liveDescriptorsV1(options:{directory:string;alive?:(pid:number,startMs?:number)=>boolean;read?:(name:string)=>Record<string,unknown>;list?:()=>readonly string[];remove?:(file:string)=>void;keep?:string}):readonly Readonly<{name:string;other:Record<string,unknown>}>[];
export function standingServiceClaimV1(options:{pids:readonly number[];resident?:()=>number;policy?:{minimumMegabytes:number;peakBasisPoints:number;refreshMilliseconds:number};claim?:(pid:number,claim:{grantMegabytes?:number;stopped:boolean;owner?:string;infrastructure?:boolean})=>void;release?:(pid:number)=>void}):Readonly<{tick():number;release():void}>;
export function readCustodiedDescriptorV1(options:{directory:string;name:string;read:(name:string)=>Record<string,unknown>;platform?:string;windows?:unknown}):Record<string,unknown>;
export function olderBusyServiceV1(options:{directory:string;tag:string;since:number;identity?:{root?:string;state?:string};alive?:(pid:number,startMs?:number)=>boolean;read?:(name:string)=>Record<string,unknown>;readWitness?:(name:string)=>Record<string,unknown>;list?:()=>readonly string[];nowMs?:number;staleMilliseconds?:number;stuck?:(other:Record<string,unknown>,name:string)=>void}):Readonly<{pid:number;busy:number;startMs?:number;instance?:string;workSequence?:number}>|undefined;
export function liveServicesV1(options:{directory:string;root?:string;alive?:(pid:number,startMs?:number)=>boolean;read?:(name:string)=>Record<string,unknown>;list?:()=>readonly string[]}):readonly Readonly<{pid:number;implementation:string;startedAt:number;busy:number;stopping:boolean;endpoint:string;clients:readonly string[]}>[];
export function liveGenerationsV1(options:{directory:string;identity?:{root?:string;state?:string};alive?:(pid:number,startMs?:number)=>boolean;read?:(name:string)=>Record<string,unknown>;list?:()=>readonly string[]}):readonly Readonly<{implementation:string;pid:number;startedAt:number;busy:number}>[];
export function drainCutDueV1(input:{reason:string;nowMs:number;beganMs:number;consumers:number;graceMilliseconds?:number}):boolean;
export function supersededDrainDueV1(input:{supersededSinceMs:number|undefined;nowMs:number;connections:number;inFlight:number;graceMilliseconds:number}):boolean;
/** 🏃 Whether a run of the checkout `root` holds a live capacity grant (touched within two minutes, its `checkout` inside `root`). */
export function runInFlightV1(root:string,options?:{directory?:string;at?:number}):Promise<boolean>;
export function keepaliveDueV1(options:{stage:"starting"|"attached";held:boolean|undefined;sentAt:number;now:number;intervalMilliseconds:number}):boolean;
/** 🔒️ Renders in each language why a slice load waits for a graph writer lock and who holds it. */
export function renderLeaseWaitV1(wait:Readonly<{lock:Readonly<{kind:string;number?:number}>;resource:string;position:number;queued:number;pid:number;seconds:number;state?:string;agent?:string;phase?:string;done?:number;total?:number;etaMinutes?:number}>,seconds:number,languages?:readonly string[]):Partial<Record<"en"|"de",string>>;

/** 📤 Writes one frame to a host connection: a progress frame is dropped while the socket drains, any other waits for the drain first, and `connection.sentAt` records `now()` at the write. */
export function sendHostFrameV1(connection:{socket:{destroyed?:boolean;writable?:boolean;write(bytes:Uint8Array):boolean;once(event:string,listener:()=>void):unknown;off(event:string,listener:()=>void):unknown};sentAt:number;waitingForDrain:Promise<void>|undefined},frame:object,now:()=>number):Promise<void>;

/** 💽 Frees spilled slices, oldest first and never the one about to be written, until the directory's device has room for the next slice body; leftover temporary files of failed writes go first. The room comes from the device's own free-space quote, so a small runtime filesystem never fails a write that evicting a stale slice would have admitted. */
export function makeRoomV1(directory: string, keep: string, bytes: number): void;
/** 🧮️ What one slice reservation asked, was granted, or waits on. */
export interface HostSliceReservationV1{readonly requested:number;readonly granted?:number;readonly wait?:Readonly<{reason:string;active:number;queued:number;spareMegabytes:number;floorMegabytes:number;minimumMegabytes:number;waitedSeconds:number}>}
/** 🪪️ Renders the gate's reason in the connection's language without naming unobserved capacity. */
export function renderSliceReservationV1(reservation: HostSliceReservationV1, seconds: number, languages?: readonly string[]): Partial<Record<"en"|"de",string>>;
export function sameCheckoutV1(left:{root?:string;state?:string}|undefined,right:{root?:string;state?:string}|undefined):boolean;
/** 🪑️ Names localized aggregate slot state without exposing any owner identities. */
export const sliceProgressTextKeyV1:(decision:Readonly<{key:string;kind?:string}>)=>string;
/** ⏱️ Tracks unobserved worker time after host admission. */
export function sliceQuietSinceV1(previous:number|undefined,now:number,detail?:Readonly<{phase?:unknown;decision?:Readonly<{key?:unknown}>}>,observed?:boolean):number|undefined;
/** 🌊️ Samples progress during socket backpressure and sends reliable frames once the socket can accept more data. */
export function sendHostFrameV1(connection:{socket:{destroyed:boolean;writable:boolean;write(data:unknown):boolean;once(event:string,listener:()=>void):unknown;off(event:string,listener:()=>void):unknown};sentAt?:number;waitingForDrain?:Promise<void>},frame:object,now:()=>number):Promise<void>;

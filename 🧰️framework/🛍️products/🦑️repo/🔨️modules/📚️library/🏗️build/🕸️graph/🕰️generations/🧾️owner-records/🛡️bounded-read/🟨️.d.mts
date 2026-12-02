import type {EnvironmentIndexV1} from "../../🧩️environment-components/🟨️.mjs";
import type {OwnerRecordStoreV1} from "../🟨️.mjs";
import type {EnvPinStoreV1} from "../📌️env-pins/🟨️.mjs";
import type {PartRecordStoreV1} from "../🌐️part-records/🟨️.mjs";
import type {OverlayReadV1} from "../🔁️verifier-loop/🫧️overlay-read/🟨️.mjs";
/** 📏️ The declared budget of a whole read. */
export interface ReadBudgetPolicyV1{readonly version:1;readonly maximumMegabytes:number;readonly maximumSeconds:number;readonly segmentSeconds:number;readonly maximumSegments:number;readonly sampleMilliseconds:number;readonly observeSlice:number;readonly checkpoint:string;readonly fastLane:{readonly maximumRoots:number;readonly maximumOwners:number};readonly preflight:{readonly seconds:number;readonly environment:string;readonly modules:readonly string[]}}
export const READ_BUDGET_POLICY_V1:ReadBudgetPolicyV1;
export const READ_BUDGET_MESSAGES_V1:Readonly<Record<"en"|"de",Readonly<Record<string,string>>>>;
export type ReadBudgetVerdictV1="memory"|"segment"|"time";
export type ReadBudgetMessageKeyV1="paused"|"resumed"|"overBudget"|"resuming"|"preflightFailed"|"preflightTimeout"|"fastLane";
/** 💬️ Renders one message in the language the caller resolved. */
export declare function renderReadBudgetMessageV1(key:ReadBudgetMessageKeyV1,fields:Readonly<Record<string,string|number>>,language:"en"|"de"):string;
/** ⚖️ The verdict on a read. */
export declare function decideReadBudgetV1(input:{policy?:ReadBudgetPolicyV1;elapsedSeconds:number;segmentSeconds:number;residentMegabytes:number}):ReadBudgetVerdictV1|undefined;
/** ⏱️ The meter of one segment. */
export declare function createReadBudgetV1(input?:{policy?:ReadBudgetPolicyV1;now?:()=>number;startedAt?:number;resident?:()=>number;schedule?:(run:()=>unknown,milliseconds:number)=>()=>void}):Readonly<{signal:AbortSignal;verdict:()=>ReadBudgetVerdictV1|undefined;check:()=>ReadBudgetVerdictV1|undefined;stop:()=>void}>;
/** 📌️ The progress checkpoint of a whole read. */
export interface ReadCheckpointV1{readonly version:1;readonly segment:number;readonly reason:ReadBudgetVerdictV1;readonly done:number;readonly total:number;readonly implementation:string;readonly environment:string|null;readonly at:number}
export declare function createReadCheckpointV1(input:{fs:{read(path:string):Promise<Uint8Array|undefined>;write(path:string,bytes:Uint8Array,options?:{ifAbsent?:boolean}):Promise<boolean|void>;remove(path:string):Promise<unknown>};root:string;now?:()=>number}):Readonly<{save:(input:{segment:number;reason:ReadBudgetVerdictV1;done:number;total:number;implementation:string;environment?:string|null})=>Promise<ReadCheckpointV1>;load:()=>Promise<ReadCheckpointV1|undefined>;clear:()=>Promise<void>}>;
/** 🔁️ Runs a whole read inside the budget. */
export declare function runBoundedReadV1<R extends {reason:string;usable?:number;total?:number;observed?:number;confirmed?:boolean}>(input:{run:(input:{signal:AbortSignal;segment:number}) =>Promise<R>;release?:()=>Promise<unknown>;resident?:()=>number;checkpoint?:ReturnType<typeof createReadCheckpointV1>;policy?:ReadBudgetPolicyV1;now?:()=>number;signal?:AbortSignal;say?:(key:ReadBudgetMessageKeyV1,fields:Readonly<Record<string,string|number>>)=>void;schedule?:(run:()=>unknown,milliseconds:number)=>()=>void;implementation?:string;environment?:string|null}):Promise<Readonly<Omit<R,"reason">&{reason:string;stopped?:ReadBudgetVerdictV1;done?:number;megabytes?:number;seconds?:number;segments:number;paused:readonly ReadBudgetVerdictV1[]}>>;
/** 🛫️ The module urls of the farm preflight that exist here. */
export declare function preflightModulesV1(build?:string):string[];
export type ImportProbeV1=(urls:readonly string[],input?:{signal?:AbortSignal})=>Promise<{ok:true}|{ok:false;module:string;detail:string}>;
/** 🧪️ The production probe of the preflight. */
export declare function importProbeV1(input?:{execPath?:string;spawnProcess?:(...input:any[])=>any;environment?:NodeJS.ProcessEnv}):ImportProbeV1;
/** 🚦️ Loads the farm modules once before a long read. */
export declare function preflightImportsV1(input:{urls?:readonly string[];probe?:ImportProbeV1;seconds?:number;signal?:AbortSignal;language:"en"|"de"}):Promise<Readonly<{ok:true;checked:number}>>;
/** ⚡️ Answers a small plan from the owner records. */
export declare function serveSmallPlanV1(input:{read:OverlayReadV1;records:OwnerRecordStoreV1;pins:EnvPinStoreV1;parts:PartRecordStoreV1;roots:readonly string[];implementation:string;by:string;now?:()=>number;signal?:AbortSignal;say?:(key:any,fields:any)=>void;limits?:{maximumRoots:number;maximumOwners:number};batch?:number}):Promise<Readonly<{reason:string;closure:readonly string[];confirmed:boolean;published:number}>>;

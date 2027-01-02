/** ✅️ Says that this text hands the ticket of a waiting command to the front door. */
export const WAITS_OUTSIDE_V1:true;
export type StaleReexecOutcomeV1=Readonly<{status:"completed"}|{status:"yielded"|"exhausted"|"reexecuted";code:number}>;
export function launchReplacementProcessV1(options:{execPath:string;args:readonly string[];environment:Readonly<Record<string,string|undefined>>;started?:(pid:number)=>void}):Promise<number>;
export function runWithStaleReexecV1(run:()=>Promise<void>,options?:{environment?:Readonly<Record<string,string|undefined>>;outermost?:boolean;canRestart?:()=>boolean;argv?:readonly string[];execPath?:string;execArgv?:readonly string[];launch?:typeof launchReplacementProcessV1;write?:(text:string)=>void;ranMilliseconds?:number;progressed?:()=>boolean;sleep?:(milliseconds:number)=>Promise<void>;now?:()=>number;settle?:typeof settleHalfEditedLoadV1;parentPid?:number;resume?:(argv:readonly string[],skipped?:ReadonlySet<string>)=>readonly string[];yielded?:(environment:Readonly<Record<string,string|undefined>>)=>Promise<Readonly<Record<string,string>>|undefined>}):Promise<StaleReexecOutcomeV1>;

/** 🧾️ The stale implementation a run yielded for. */
export type StaleImplementationV1=NonNullable<ReturnType<typeof import("../🟨️.mjs").staleImplementationOfV1>>;
/** 🧬️ Names the live values of the stamps that moved: a restart that finds other live values than the one before followed a tree that kept moving under it (a peer edit), a restart that finds the same ones again did not converge. */
export function movedSignatureV1(stale: StaleImplementationV1): string;
/** 🧭️ Names what asked for a restart: the path and reason of a concurrent edit, the declared stamps that moved, or the half-edited module; empty when a nested command only passed on its exit code. */
export function restartCauseV1(stale: StaleImplementationV1): string;

export type ReplacementEnvironmentV1=Readonly<Record<string,string|undefined>>;
/** 🧷️ Registers how the replacement of this command resumes what it already finished; returns the function that withdraws it. */
export function registerRestartResumptionV1(owner:string,rewrite:(argv:readonly string[])=>readonly string[]|undefined,retain?:(pid:number)=>Promise<void>|void):()=>void;
/** 🤲️ Hands every registered custody to the supervisor process `pid`; names the owners whose handover failed. */
export function retainRestartResumptionsV1(pid:number):Promise<Set<string>>;
/** 🧶️ The command line a replacement starts with: `argv` after every registered resumption rewrote it. */
export function resumedArgumentsV1(argv:readonly string[],skipped?:ReadonlySet<string>):string[];
/** 🔁️ Runs the replacements of one command one after the other as the only child of this process. */
export function superviseReplacementsV1(options:{launch:typeof launchReplacementProcessV1;execPath:string;execArgv:readonly string[];argv:readonly string[];environment:ReplacementEnvironmentV1;first:ReplacementEnvironmentV1;channelRoot?:string}):Promise<number>;
/** ⏳️ Waits for the module a failed load names to be quiet and tells whether the failure was an edit in flight. */
export function settleHalfEditedLoadV1(stale:Readonly<{origin:string;path?:string}>,options?:{sleep?:(milliseconds:number)=>Promise<void>;quiet?:(path:string,spent:number)=>number;age?:(path:string)=>number|undefined;now?:()=>number;freeRestarts?:number}):Promise<boolean>;

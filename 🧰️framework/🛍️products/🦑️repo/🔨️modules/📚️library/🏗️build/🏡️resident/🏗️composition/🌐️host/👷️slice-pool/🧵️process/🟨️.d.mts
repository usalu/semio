export const SLICE_REQUEST_VARIABLE_V1:string;
export const SLICE_SPOOL_VARIABLE_V1:string;
export function createProcessWorkerV1(url:URL|string,data:unknown,env:Record<string,string|undefined>,options?:{spawn?:unknown;graceMilliseconds?:number;platform?:string;exitDrainBoundMilliseconds?:number}):{pid?:number;alive():boolean;send(message:unknown):boolean;on(event:"message"|"error"|"exit",listener:(value:any)=>void):void;terminate():Promise<void>};
export const workerData:any;
export const parentPort:{postMessage(message:unknown):void};
export function endWithPoolV1(options?:{channel?:{once(event:"disconnect",listener:()=>void):unknown;off(event:"disconnect",listener:()=>void):unknown};end?:()=>void}):()=>void;
export function errorMessageV1(error:unknown):{message:string;stack:string;data?:Record<string,unknown>;refusal?:{code:string;key:string;values:Record<string,unknown>}};
export function errorOfMessageV1(message:{type?:string;message:string;stack?:string;data?:Record<string,unknown>;refusal?:{code:string;key:string;values:Record<string,unknown>}}):Error&Record<string,any>;

/** 🗣 The line of a worker's last words that says why it ended: the last line that names an error, else the last line, without colour codes and at most 300 characters; nothing when the worker said nothing. */
export function workerCauseV1(text: string|undefined): string;
/** 📡️ Adapts the native owner's bounded stream to the resident process contract. */
export function observeSliceProcessV1(child:Pick<import("node:events").EventEmitter,"on"|"once">&Readonly<{
 pid:number;stderr:import("node:stream").Readable;exitCode:number|null;signalCode:string|null;connected:boolean;send(message:unknown):boolean;
}>,spool:string,options:{terminate():Promise<void>}):ReturnType<typeof createProcessWorkerV1>&{pid:number;stderrTail():string};
/** 📥️ Receives the resident supervisor's existing worker control for either transport. */
export function onSliceWorkerMessageV1(listener:(message:{type?:string})=>void):void;

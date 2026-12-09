export const SLICE_REQUEST_VARIABLE_V1:string;
export const SLICE_SPOOL_VARIABLE_V1:string;
/** 🪆️ The captured loader a slice worker starts from: its implementation id, the snapshot text it reads, and the command, arguments and environment of the loader. */
export type CapturedSliceProcessV1=Readonly<{implementation:string;text():string;command:string;arguments:readonly string[];environment:Readonly<Record<string,string|undefined>>}>;
/** 🪆️ How one slice worker starts from the snapshot its parent runs from: the captured loader with the digest of that snapshot and the worker role, the private snapshot file the loader reads and the variables every captured process gets. */
export function capturedSliceLaunchV1(captured:CapturedSliceProcessV1):Readonly<{command:string;module:string;arguments:readonly string[];environment:Readonly<Record<string,string|undefined>>}>;
export function createProcessWorkerV1(url:URL|string,data:unknown,env:Record<string,string|undefined>,options?:{spawn?:unknown;graceMilliseconds?:number;platform?:string;exitDrainBoundMilliseconds?:number;captured?:CapturedSliceProcessV1}):{pid?:number;alive():boolean;send(message:unknown):boolean;on(event:"message"|"error"|"exit",listener:(value:any)=>void):void;terminate():Promise<void>};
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
}>,spool:string,options:{terminate():Promise<void>;log?:(chunk:Buffer)=>void}):ReturnType<typeof createProcessWorkerV1>&{pid:number;stderrTail():string};
/** 📥️ Receives the resident supervisor's existing worker control for either transport. */
export function onSliceWorkerMessageV1(listener:(message:{type?:string})=>void):void;

export function createSliceLogV1(environment:Readonly<Record<string,string|undefined>>,pid:number|undefined,now?:()=>number):((chunk:Buffer|string)=>void)|undefined;

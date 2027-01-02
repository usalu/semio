export type ReplacementEnvironmentV1=Readonly<Record<string,string|undefined>>;
/** 🧼️ The environment a replacement starts with: without the variables that bind it to the sealed front door that asked for the restart. */
export function replacementEnvironmentV1(environment:ReplacementEnvironmentV1):Record<string,string|undefined>;
/** 🛰️ The supervision this process runs under, when its actual parent is the supervisor named in its environment. */
export function supervisionOfV1(environment:ReplacementEnvironmentV1,parentPid?:number):Readonly<{channel:string;nonce:string;pid:number}>|undefined;
/** 🪢️ The variable that names the process between a supervisor and its worker. */
export const RESTART_RELAY_ENVIRONMENT_V1:string;
/** 🪢️ The environment a process between a supervisor and its worker gives the worker, so the worker still answers to that supervisor. */
export function relaySupervisionV1(environment:ReplacementEnvironmentV1,parentPid?:number,pid?:number):ReplacementEnvironmentV1;
/** 📥️ Takes the replacement request a worker left in its channel. */
export function takeReplacementRequestV1(channel:string,nonce:string,child?:number):Readonly<{argv:readonly string[];environment:Readonly<Record<string,string>>}>|undefined;
/** 📤️ Asks the supervisor that started this worker for the replacement. */
export function requestReplacementV1(supervision:Readonly<{channel:string;nonce:string}>,argv:readonly string[],delta:ReplacementEnvironmentV1):void;
/** 🔁️ Runs one command as the supervisor of its workers: a worker that ends with the restart exit code after leaving a request is replaced by the next one; answers the exit code of the last worker. */
export function superviseWorkersV1(options:{argv:readonly string[];environment:ReplacementEnvironmentV1;run:(argv:readonly string[],environment:Record<string,string|undefined>)=>Promise<number|undefined>;channelRoot?:string}):Promise<number|undefined>;

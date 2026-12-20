export interface StallLoadPolicyV1{readonly maximumMilliseconds:number;readonly cpuProbeMilliseconds:number;readonly cpuProgressMilliseconds:number;readonly cpuTimeoutMilliseconds:number;readonly platforms:readonly string[];readonly table:Readonly<{command:string;arguments:readonly string[]}>}
export const STALL_LOAD_POLICY_V1:StallLoadPolicyV1;
export function startLoadPerCoreV1(load?:readonly number[],cores?:number):number;
export function stallLimitMillisecondsV1(baseMilliseconds:number,loadPerCore:number,policy?:StallLoadPolicyV1):number;
export function cpuTimeMillisecondsV1(text:string):number|null;
export function treeCpuMillisecondsV1(text:string,root:number):number|null;
export function readTreeCpuMillisecondsV1(pid:number,options?:{platform?:string;policy?:StallLoadPolicyV1;run?:(policy:StallLoadPolicyV1)=>Promise<string>}):Promise<number|null>;
export function createCpuProgressV1(options:{pid:()=>number|null|undefined;read?:(pid:number)=>Promise<number|null>|number|null;now?:()=>number;policy?:StallLoadPolicyV1}):()=>boolean;

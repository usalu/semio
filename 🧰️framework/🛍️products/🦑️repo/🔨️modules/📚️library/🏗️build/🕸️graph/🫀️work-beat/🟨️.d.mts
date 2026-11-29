/** 🫀️ Counts one unit of work of the closure derivation of this process. */
export function noteInferenceWorkV1():void;
/** 🧮️ The units of work this process finished so far. */
export function inferenceWorkV1():number;
/** 📡️ Samples the work counter into `emit({beats})` every `milliseconds` until the returned function stops it. */
export function startWorkBeatV1(options:{emit:(event:{beats:number})=>void;milliseconds:number;read?:()=>number;timer?:(run:()=>void,milliseconds:number)=>unknown;stop?:(handle:unknown)=>void}):()=>void;

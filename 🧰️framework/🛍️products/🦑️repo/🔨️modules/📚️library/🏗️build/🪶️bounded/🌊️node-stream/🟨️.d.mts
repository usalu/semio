/** 🌊 Streams the neutral nodes of a part one byte-budgeted batch at a time instead of holding a second copy of every node. */
export type NodeBatchV1=readonly (readonly [string,unknown])[];
export function planNodeBatchesV1(sizes:readonly number[],budgetBytes:number):number[][];
export function assembleOwnersEagerV1(projects:Record<string,any>,neutralize:(target:Record<string,any>,label:string)=>unknown):Record<string,any>;
export function streamNeutralOwnersV1(options:{names:readonly string[];read:(name:string)=>any;neutralize:(target:Record<string,any>,label:string)=>unknown;estimate:(node:unknown)=>number;budgetBytes:number;signal?:AbortSignal}):AsyncGenerator<NodeBatchV1>;

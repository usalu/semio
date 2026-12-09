/** 🪡 Light owner records, the metadata fold of one owner and the streamed tail of a part read. */
import type{NodeBatchV1}from"../🟨️.mjs";
export const lightOwnerV1:(node:any)=>any;
export const withMetadataV1:(project:any,value:any)=>any;
export function assembleTailEagerV1(projects:Record<string,any>,metadata:Record<string,any>,neutralize:(target:Record<string,any>,label:string)=>unknown):Record<string,any>;
export function streamTailV1(options:{names:readonly string[];read:(name:string)=>any;metadata:Record<string,any>;neutralize:(target:Record<string,any>,label:string)=>unknown;estimate:(node:unknown)=>number;budgetBytes:number;signal?:AbortSignal}):AsyncGenerator<NodeBatchV1>;

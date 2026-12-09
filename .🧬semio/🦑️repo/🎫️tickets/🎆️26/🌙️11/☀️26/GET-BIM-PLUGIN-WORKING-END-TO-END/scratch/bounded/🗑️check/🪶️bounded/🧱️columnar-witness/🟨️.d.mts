import type{PagedStringTableV1}from"/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/scratch/bounded/🗑️check/🪶️bounded/📄️paged-strings/🟨️.mjs";
/** 🧱 A string column: the interface an array of strings has for readers. */
export interface WitnessColumnV1<Row>{readonly length:number;at(index:number):Row|undefined;[Symbol.iterator]():Iterator<Row>;toJSON():Row[];residentBytes():number;}
export interface ColumnarWitnessV1{readonly paths:WitnessColumnV1<string>;readonly tuples:WitnessColumnV1<string>;readonly typed:WitnessColumnV1<[string,string,unknown]>;readonly code:WitnessColumnV1<[string,string]>;readonly live:WitnessColumnV1<string>;readonly base?:unknown;residentBytes():number;}
export function columnarWitnessV1<T>(witness:T,strings:PagedStringTableV1):T|ColumnarWitnessV1;

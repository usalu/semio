import type{PagedStringTableV1}from"/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/scratch/bounded/🗑️check/🪶️bounded/📄️paged-strings/🟨️.mjs";
/** 📊 Observation rows as path ids in typed arrays. */
export interface ColumnarRowsV1{push(row:{kind:string;path:string;fact?:unknown}):number;rowAt(index:number):{kind:string;path:string;fact?:unknown};pathIdAt(index:number):number;kindAt(index:number):string;readonly length:number;[member:string]:unknown;}
export function createColumnarRowsV1(strings:PagedStringTableV1,options?:{capacity?:number}):ColumnarRowsV1;
export function distinctPathIdsV1(rows:ColumnarRowsV1):number[];

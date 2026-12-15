import type{PagedStringTableV1}from"../📄️paged-strings/🟨️.mjs";
/** 📊 Observation rows as path ids in typed arrays. */
export interface ColumnarRowsV1{push(row:{kind:string;path:string;fact?:unknown}):number;rowAt(index:number):{kind:string;path:string;fact?:unknown};pathIdAt(index:number):number;kindAt(index:number):string;readonly length:number;residentBytes():number;[Symbol.iterator]():Iterator<{kind:string;path:string;fact?:unknown}>;}
export function createColumnarRowsV1(strings:PagedStringTableV1,options?:{capacity?:number}):ColumnarRowsV1;
export function distinctPathIdsV1(rows:ColumnarRowsV1):number[];

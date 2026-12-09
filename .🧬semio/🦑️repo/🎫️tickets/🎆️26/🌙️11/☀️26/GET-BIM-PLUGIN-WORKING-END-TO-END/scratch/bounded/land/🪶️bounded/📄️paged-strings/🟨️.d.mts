/** 🧵 A string table whose strings live in a file. */
export interface PagedStringTableV1{intern(text:string):number;at(id:number):string;readonly size:number;residentBytes():number;flush():void;close(options?:{remove?:boolean}):void;}
export function createPagedStringTableV1(options:{file:string;cacheEntries?:number;bufferBytes?:number}):PagedStringTableV1;

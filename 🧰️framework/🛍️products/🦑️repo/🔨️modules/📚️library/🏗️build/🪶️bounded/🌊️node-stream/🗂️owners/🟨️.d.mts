/** 🗂 Owner entries whose neutral node sits in a spill and is parsed back on every read, so the list of owners keeps no node resident. */
export function lazyOwnerEntriesV1(options:{batches:AsyncIterable<readonly (readonly [string,unknown])[]>;entryOf:(name:string,node:any)=>Record<string,any>;directory?:string;onParse?:(name:string)=>void}):Promise<any[]&{close():void}>;

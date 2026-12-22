export declare const buildSourceClosureNodeLoaderV1:string;
export declare function buildSourceClosureNodeArgumentsV1(snapshot:unknown,policy:unknown,heapMiB:number,executable:string):Readonly<{argv:readonly string[];bootstrap:string;digest:string;commandUnits:number}>;

/** 📥️ Selects the closed Native stdin variant of the same immutable Node kernel. */
export function buildSourceClosureNodeStdinLoaderV1(policy:Readonly<Record<string,number>>):string;

/** 🪡️ The module text the sealed Node loader compiles for one captured file: TypeScript stripped in transform mode, any other code as it is; shared by the loader and the strict parse check. */
export function sourceClosureNodeModuleTextV1(path:string,text:string,url:string,strip:(text:string,options:Readonly<{mode:"transform";sourceUrl:string}>)=>string):string;

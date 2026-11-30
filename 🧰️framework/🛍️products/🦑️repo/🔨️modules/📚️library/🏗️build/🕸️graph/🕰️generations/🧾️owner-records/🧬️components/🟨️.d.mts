import type {OwnerRecordV1} from "../🟨️.mjs";
/** 🧬️ The declared components and the components each language uses. */
export const IMPLEMENTATION_COMPONENTS_V1:Readonly<{components:Readonly<Record<string,readonly string[]>>;languages:Readonly<Record<string,readonly string[]>>}>;
export type ComponentVectorV1=Readonly<Record<string,string>>;
/** 🧬️ Admits a vector of component digests. */
export declare function componentVectorV1(vector:Readonly<Record<string,string>>):ComponentVectorV1;
/** 🪪️ The implementation id of one language. */
export declare function implementationOfV1(vector:ComponentVectorV1,language:string):string;
/** 🔬️ The components whose digest differs between two vectors. */
export declare function movedComponentsV1(before:ComponentVectorV1,after:ComponentVectorV1):string[];
/** 🧮️ The implementation id of every language. */
export declare function implementationsOfV1(vector:ComponentVectorV1):Readonly<Record<string,string>>;
/** 🧩️ Assembles owners per language under their own implementation id. */
export declare function assembleByLanguageV1(input:{names:Iterable<string>;languageOf:(name:string)=>string;vector:ComponentVectorV1;assemble:(names:readonly string[],implementation:string)=>{chosen:readonly OwnerRecordV1[];stale:readonly {name:string;component:string|undefined}[];missing:readonly string[];generation:string}}):Readonly<{chosen:readonly OwnerRecordV1[];stale:readonly {name:string;component:string|undefined}[];missing:readonly string[];generation:string;usable:number;total:number}>;

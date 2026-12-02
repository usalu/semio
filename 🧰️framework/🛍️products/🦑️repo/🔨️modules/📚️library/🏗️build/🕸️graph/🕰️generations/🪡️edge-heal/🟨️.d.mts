import type {GenerationOwnerRowV1} from "../🟨️.mjs";
type OwnerTableV1=Readonly<Record<string,Pick<GenerationOwnerRowV1,"edgesReads"|"tag">>>;
type HoldsV1=(name:string,row:any)=>boolean;
type ComponentV1={stamp(name:string,row:any):object;holds:HoldsV1};
type PlanSpecV1={stubs?:Record<string,{kind?:string;tag?:string}>;edgeStale?:readonly string[];owners?:readonly string[];discover?:readonly string[]};
/** 🪡️ Whether the row carries the digest of the components its edges read. */
export const stampedV1:HoldsV1;
/** 🪡️ The owners whose edges `holds` does not vouch for, untagged ones in `edges`, tagged ones in `tagged`. */
export function staleEdgeOwnersV1(owners:OwnerTableV1,holds:HoldsV1,pending?:Iterable<string>):{edges:string[];tagged:string[]};
/** 🪡️ The `edgeStale` field of a compute spec: unstamped or `known` stale untagged owners the build does not infer anyway. */
export function edgeStaleSpecV1(owners:OwnerTableV1,inferred:Iterable<string>,known?:Iterable<string>):{edgeStale?:string[]};
/** 🩹️ The owners a build gives their edges again (`edges`) or infers (`infer`) after its compute left stale ones. */
export function edgeHealPlanV1(input:{owners:OwnerTableV1;component:ComponentV1;environment:string;cold:boolean;healed:number;tried?:ReadonlyMap<string,string>|readonly string[]|ReadonlySet<string>;inferred?:ReadonlyMap<string,string>|readonly string[]|ReadonlySet<string>;pending?:Iterable<string>;limit?:number}):{edges:string[];infer:string[]};
/** 🚧️ Refuses a publication whose owner table holds edges the components of the environment do not vouch for. */
export function requireEdgesHoldV1(input:{owners:OwnerTableV1;component:ComponentV1;environment:string;fail:(message:string,code?:string)=>Error;wave:readonly string[];returned:ReadonlySet<string>;dropped:ReadonlySet<string>;carried?:readonly string[];cold:boolean;repair:boolean;healed:number;resumed:boolean;before:Readonly<Record<string,{edgesReads?:string}>>;previous:string|null|undefined;pending?:Iterable<string>;spec?:PlanSpecV1}):void;
/** 🪡️ Stamps the kept edges of a build (carried owners) with the digest of the components they read. */
export function carryEdgeStampsV1(input:{owners:Record<string,any>;carried?:readonly string[];returned:ReadonlySet<string>;component:ComponentV1}):void;
export {createComponentValidityV1} from "../🧩️environment-components/🟨️.mjs";

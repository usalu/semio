import type{PackedRowStoreV1}from"../../../../🧠️memory/🗜️packed-rows/🟨️.mjs";
/** ♻️ The owners one read took in this process, kept from one pass over the owners to the next. */
export interface TakenOwnerV1{readonly name:string;readonly project:unknown;readonly rows:readonly unknown[]}
export interface TakenMemoStatsV1{readonly entries:number;readonly remembered:number;readonly reused:number;readonly evictedNamed:number;readonly evictedChanged:number;readonly evictedKey:number;readonly evictedBudget:number;readonly retainedBytes:number;readonly peakBytes:number;readonly budgetBytes:number;readonly passes:number;readonly trusted:number}
export interface TakenMemoV1{
 remember(name:string,entry:{key:string;project:unknown;rows:readonly unknown[]}):boolean;
 evictReferencing(paths:readonly string[],options?:{exact?:boolean}):number;
 countReferencing(paths:readonly string[]):number;
 replay(wanted:Iterable<{name:string;key:string}>,options?:{signal?:AbortSignal}):Promise<TakenOwnerV1[]>;
 trustSurvivors():number;
 distrust():number;
 forget(name:string):boolean;
 clear():void;
 readonly size:number;
 stats():TakenMemoStatsV1;
}
/** 🎯️ What the finest invalidation asks of the workspace: whether a path is global, and whether the member entries of a directory listing changed since the owners saw them. */
export interface MovedScopeV1{readonly global:(path:string)=>boolean;readonly listing:{observe(directory:string):void;changed(directory:string):boolean;advance():void}}
export function createPathRowMatcherV1(paths:readonly string[],scope?:MovedScopeV1):(row:{kind:string;path:string})=>boolean;
export const TAKEN_MEMO_POLICY_V1:Readonly<{maximumMegabytes:number;rowBytes:number}>;
export function createTakenMemoV1(ports:{holds:(rows:readonly unknown[])=>boolean;retain:(rows:readonly unknown[])=>void;policy?:Readonly<{maximumMegabytes:number;rowBytes:number}>;store?:PackedRowStoreV1;scope?:MovedScopeV1}):TakenMemoV1;
export function keepTakenThenReleaseV1(input:{memo:TakenMemoV1|undefined;name:string;key:string|undefined;project:unknown;read:()=>readonly unknown[]|undefined;release?:()=>void}):void;

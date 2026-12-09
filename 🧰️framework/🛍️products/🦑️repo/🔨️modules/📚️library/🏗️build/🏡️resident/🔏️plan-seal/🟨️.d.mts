import type {FootprintRowV1} from "../../🧊️revision/🦶️footprint/🟦️.ts";

export type PlanSealPolicyV1=Readonly<{version:1;retainMilliseconds:number;maximumAgeMilliseconds:number;maximumBytes:number;maximumEntries:number;maximumEntryBytes:number;presentationOptions:readonly Readonly<{name:string;value:"separate"|"none"|"attached"}>[]}>;
export const PLAN_SEAL_POLICY_V1:PlanSealPolicyV1;
export const PLAN_SEAL_KEY_FIELDS_V1:readonly string[];
export type SealedTaskRowV1=Readonly<{id:string;dependsOn:readonly string[];cacheable:boolean;outputs:readonly string[];root:string;target:string;declaration:unknown}>;
export type SealedPlanEntryV1=Readonly<{version:1;key:string;revision:string;rows:readonly SealedTaskRowV1[];slice?:Readonly<Record<string,unknown>>;footprint:readonly FootprintRowV1[];sealedAtMs:number}>;
export type PlanSealKeyFieldsV1=Readonly<{implementation:string;root:string;tool?:string;graphPolicy?:string;targets:readonly string[];arguments?:readonly string[];snapshot?:string}>;
export function canonicalPlanArgumentsV1(args:readonly string[]):string[];
export function planSealKeyV1(fields:PlanSealKeyFieldsV1):string;
export function sealedPlanEntryV1(entry:unknown,key:string):entry is SealedPlanEntryV1;
export type PlanSealStoreV1=Readonly<{read(key:string):Promise<SealedPlanEntryV1|undefined>;write(key:string,entry:SealedPlanEntryV1):Promise<Readonly<{written:boolean;bytes:number;reason?:"size"}>>}>;
export function createPlanSealStoreV1(options:Readonly<{directory:string;now?:()=>number;policy?:PlanSealPolicyV1}>):PlanSealStoreV1;
export function planSealLineV1(key:"reused"|"written"|"moved"|"repin"|"refused",fields?:Readonly<Record<string,string|number>>):string;

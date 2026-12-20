export type SignatureClassV1="stable"|"certificate"|"cdhash"|"unsigned"|"unknown";
export const STABLE_IDENTITY_POLICY_V1:Readonly<{version:2;identifiers:Readonly<Record<"repo"|"host"|"status",string>>;machine:Readonly<{state:string}>;requirement:string;platforms:readonly string[];tool:string;timeoutMilliseconds:number;environment:string;modes:readonly string[]}>;
export function requirementV1(kind:"repo"|"host"|"status",sha1:string):string;
export function classifyRequirementV1(text:string):SignatureClassV1;
export function signatureClassV1(path:string,options?:{platform?:string;run?:(file:string,args:string[])=>{status:number;output:string}}):SignatureClassV1;
export function identityDigestV1(path:string,options?:{platform?:string;run?:(file:string,args:string[])=>{status:number;output:string}}):string|undefined;
export function verifyExpressionV1(requirement:string):string;
export function verifyStableIdentityV1(path:string,pin:string,options?:{platform?:string;run?:(file:string,args:string[])=>{status:number;output:string}}):boolean;
export function signStableIdentityV1(path:string,options?:{kind?:"repo"|"host"|"status";platform?:string;environment?:Record<string,string|undefined>;run?:(file:string,args:string[])=>{status:number;output:string};home?:string}):Promise<{state:"signed"|"already";requirement:string}|{state:"unsupported"}|{state:"failed";reason:string}>;

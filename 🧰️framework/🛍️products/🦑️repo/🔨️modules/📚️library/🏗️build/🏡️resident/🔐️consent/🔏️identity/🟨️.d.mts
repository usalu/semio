export type SignatureClassV1="stable"|"certificate"|"cdhash"|"unsigned"|"unknown";
export const STABLE_IDENTITY_POLICY_V1:Readonly<{version:1;identifier:string;requirement:string;platforms:readonly string[];tool:string;timeoutMilliseconds:number;environment:string;modes:readonly string[]}>;
export function classifyRequirementV1(text:string):SignatureClassV1;
export function signatureClassV1(path:string,options?:{platform?:string;run?:(file:string,args:string[])=>string}):SignatureClassV1;
export function identityDigestV1(path:string,options?:{platform?:string;run?:(file:string,args:string[])=>string}):string|undefined;
export function signStableIdentityV1(path:string,options?:{platform?:string;environment?:Record<string,string|undefined>;run?:(file:string,args:string[])=>string}):{state:"signed"|"already"|"unsupported"}|{state:"failed";reason:string};

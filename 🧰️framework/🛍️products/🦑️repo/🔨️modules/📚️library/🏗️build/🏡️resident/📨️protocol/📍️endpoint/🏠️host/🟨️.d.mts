export function workspaceIdV1(root:string):string;
export const HOST_SOCKET_BYTES_V1:96;
export function checkoutRootOfV1(directory?:string):string;
export class HostRuntimePathErrorV1 extends Error{code:"runtime-path";base:string;bytes:number;constructor(base:string,bytes:number);}
export interface HostIdentityV1{implementation:string;root:string;state:string;execution?:string;}
export interface HostEndpointsV1{tag:string;identity:HostIdentityV1;directory:string;endpoint:string;key:string;descriptor:string;lock:string;log:string;exits:string;}
export function hostEndpointsV1(implementation:string,environment?:Record<string,string|undefined>,platform?:string,user?:string,root?:string,executionOverride?:string|null):HostEndpointsV1;
export const HOST_LOG_KEEP_V1:16;
export function hostLogPathV1(state:string,directory:string,tag:string):string;
export function prepareHostLogV1(log:string,keep?:number):void;
export function hostExecutionFingerprintV1(environment:Record<string,string|undefined>,implementation:string,root:string):string|undefined;
export function validateHostPartitionIdentityV1(group:string,claimedGroup:string|undefined,door:string,claimedDoor:string|undefined,implementation:string):void;

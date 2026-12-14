export type ConsentBlockedDoorV1="cli"|"service"|"sidecar"|"worker-stage";
export type ConsentBlockedVerdictV1=Readonly<{state:"ok"|"unprotected"|"denied"|"waiting";folder:string;cause?:"denied"|"timeout";step?:"start"|"read"|"write";place?:string;error?:string}>;
export type ConsentBlockedFaultV1=Readonly<{version:1;fault:"consent-blocked";door:ConsentBlockedDoorV1;cause:"denied"|"timeout";step:"start"|"read"|"write";folder:string;root:string;place:string;binary:string;identity:"same"|"changed"|"unknown";signature:string;atMs:number;exit:4;en:string;de:string;userStep:Readonly<{en:string;de:string}>}>;
export const CONSENT_BLOCKED_POLICY_V1:Readonly<Record<string,unknown>>;
export function consentBlockedWindowV1(environment?:Readonly<Record<string,string|undefined>>):number;
export function judgeConsentChildV1(message:unknown,place:Readonly<{root:string;folder:string}>):ConsentBlockedVerdictV1;
export function probeConsentBlockedV1(root:string,options?:Readonly<Record<string,unknown>>):Promise<ConsentBlockedVerdictV1>;
export function consentBlockedFaultV1(verdict:ConsentBlockedVerdictV1,options:Readonly<{root:string;binary:string;door:ConsentBlockedDoorV1;identity?:"same"|"changed"|"unknown";signature?:string;now?:()=>number;timeoutMilliseconds?:number}>):ConsentBlockedFaultV1;
export function refuseConsentBlockedV1(fault:ConsentBlockedFaultV1):Error;
export function gateConsentBlockedV1(root:string,options:Readonly<{door:ConsentBlockedDoorV1;binary?:string;trustFreshGrant?:boolean;commandTree?:boolean;probe?:(root:string,options?:Readonly<Record<string,unknown>>)=>Promise<ConsentBlockedVerdictV1>;platform?:string;home?:string;environment?:Record<string,string|undefined>;timeoutMilliseconds?:number;now?:()=>number}>):Promise<Readonly<{verdict:ConsentBlockedVerdictV1;fault:ConsentBlockedFaultV1|undefined}>>;
type ConsentPlaceV1=Readonly<{platform?:string;home?:string;environment?:Readonly<Record<string,string|undefined>>}>;
/** 🪪️ The binary macOS judges the consent for: the stable public entry for a generation binary, every other path itself. */
export function responsibleBinaryV1(executable:string,options?:Readonly<{platform?:string;home?:string}>):string;
/** 🧷️ The binary macOS holds responsible for this process, `undefined` where the system does not tell. */
export function resolveResponsibleBinaryV1(options?:ConsentPlaceV1&Readonly<{pid?:number;responsible?:(pid:number,options:Readonly<{platform:string}>)=>Promise<number|undefined>|number|undefined;executableOf?:(pid:number)=>string|undefined}>):Promise<string|undefined>;
/** ✅️ Records that this binary passed the probe for this checkout. */
export function rememberConsentGrantV1(root:string,binary:string,options?:ConsentPlaceV1&Readonly<{digest?:(path:string)=>string|undefined;stamp?:(path:string)=>string|undefined;now?:()=>number}>):void;
/** ⏩️ Whether a passing probe of this checkout is recent enough to trust. */
export function consentGrantFreshV1(root:string,options?:ConsentPlaceV1&Readonly<{stamp?:(path:string)=>string|undefined;now?:()=>number}>):boolean;
/** 🪪️ Whether the identity of a binary is the one that last passed the probe. */
export function consentIdentityStateV1(root:string,binary:string,options?:ConsentPlaceV1&Readonly<{digest?:(path:string)=>string|undefined}>):"same"|"changed"|"unknown";

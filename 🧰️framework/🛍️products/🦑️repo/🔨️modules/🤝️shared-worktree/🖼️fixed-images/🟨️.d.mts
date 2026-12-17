export const fixedImagesPlatformV1:string;
export type FixedImageCodeV1="attach-timeout"|"attach-busy"|"attach-refused"|"attach-readonly";
export type FixedImageRowV1={name:string;image:string;mount:string;record:string};
export type FixedImagesResultV1={attached:string[];present:string[];failed:{name:string;code:FixedImageCodeV1;message:string}[];forced:{name:string;device:string;pid:number}[];retries:{name:string;attempt:number;attempts:number;seconds:number;message:string}[]};
export type FixedImagesPortsV1={detach(mount:string,image:string):{ok:boolean;message:string};repair(image:string):{ok:boolean;message:string};mountTable():string;mountSnapshot():string|null;imageInventory():unknown[]|null;markers(mount:string):unknown;attach(mount:string,image:string,fallback?:boolean):{ok:boolean;message:string;timedOut?:boolean};stale(image:string):{device:string;pid:number}[];detachForce(device:string,image:string):{ok:boolean;message:string};alive(pid:number):boolean;wedged():boolean;sleep(milliseconds:number):void};
export const fixedImagePolicyV1:{version:number;attachTimeoutMilliseconds:number;infoTimeoutMilliseconds:number;detachTimeoutMilliseconds:number;maximumAttempts:number;backoffMilliseconds:number[];busyTexts:string[];retryableCodes:string[];fallbackArguments:string[];probeArguments:string[];probeMilliseconds:number;markers:string[];markerDirectoryMode:number;markerMode:number};
export function fixedImageCodeV1(ran:{message?:string;timedOut?:boolean}):FixedImageCodeV1;
export type FixedImageMarkersV1={created:string[];present:string[];failed:{path:string;code:string}[]};
export function ensureFixedImageMarkersV1(root:string):FixedImageMarkersV1;
export function fixedImagesV1(root:string):FixedImageRowV1[];
export function mountedInV1(table:string,mount:string):boolean;
export function fixedImageRecordedV1(image:string,record:string):boolean;
export function attachFixedImagesV1(root:string,options?:{platform?:string;only?:readonly string[];keepReadOnly?:boolean;quarantineMarkers?:boolean;ports?:Partial<FixedImagesPortsV1>;say?:(line:string)=>void}):FixedImagesResultV1;
export function fixedImagesNoticesV1(result:FixedImagesResultV1):string[];
export function danglingModulesV1(root:string):boolean;
/** 🔒️ Whether a mount point is mounted read-only in `mount` output. */
export function readOnlyInV1(table:string,mount:string):boolean;
/** 🔒️ Whether a mounted volume has ownership enforcement disabled. */
export function noOwnersInV1(table:string,mount:string):boolean;
/** 🛡️ Preserves known empty service markers while the caller holds exclusive image custody. */
export function quarantineFixedImageMarkersV1(row:FixedImageRowV1,ports:Pick<FixedImagesPortsV1,"mountSnapshot"|"imageInventory">):boolean;
/** 🔎️ Confirms the recorded image is mounted at its location with ownership enabled. */
export function fixedImageOwnedV1(row:FixedImageRowV1,ports?:Pick<FixedImagesPortsV1,"mountSnapshot"|"imageInventory">):boolean;

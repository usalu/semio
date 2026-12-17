import type {PlatformV1,ToolRootsV1} from "../🪪️identity/🟦️.ts";
import type {KeyComponentsV1} from "../📦️wire/🟦️.ts";

export type SpoolJobV1={version:1;key:string;localKey:string;slot:string;crate:string;cwd:string;workspace:string|null;laneRoot:string|null;owner:string;claimed:boolean;offer?:boolean;run?:boolean;tools?:ToolRootsV1;hint?:{neutralKey:string;kinds:string[]};keyComponents?:KeyComponentsV1;costMs:number;platform:PlatformV1;queuedMs:number;attempts?:number;notBeforeMs?:number;fullSinceMs?:number;deferredBy?:string};

export type FleetUploadPortV1=Readonly<{enqueueUploadV1(root:string,job:SpoolJobV1,bound?:number):boolean;markOfferedV1(root:string,key:string):void;offeredV1(root:string,key:string):boolean;startUploaderV1(root:string,environment:Readonly<Record<string,string|undefined>>,options?:Readonly<{parent?:number}>):boolean;drainUploadsV1(root:string,environment:Readonly<Record<string,string|undefined>>,options?:Readonly<{idleMilliseconds?:number;takeover?:boolean}>):Promise<unknown>}>;
let port:FleetUploadPortV1|undefined;
export function registerFleetUploadPortV1(value:FleetUploadPortV1):void{port=value;}
export function fleetUploadPortV1():FleetUploadPortV1{if(!port)throw Error("Fleet upload capability is unavailable");return port;}

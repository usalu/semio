export declare const OWNER_FARM_V1:Readonly<{version:number;maximumChildren:number;childBytes:number;recycleBytes:number;heavyRows:number;heavyChildBytes:number;maximumHeavyChildren:number;heavyIdleMilliseconds:number;batch:number;requestTimeoutMilliseconds:number;startTimeoutMilliseconds:number;failuresToStop:number;idleMilliseconds:number;environment:string;disabledValue:string}>;
export declare const ownerFarmOffV1:(environment?:Record<string,string|undefined>)=>boolean;
export declare const ownerFarmSizeV1:(capacity:{cpus:number;availableBytes:number})=>number;
export declare function ownerFactsFarmV1(workspaceRoot:string,options?:{environment?:Record<string,string|undefined>;capacity?:{cpus:number;availableBytes:number};size?:number;spawn?:Function;module?:string}):Readonly<{size:number;ready():boolean;discover(request:Readonly<Record<string,unknown>>,signal?:AbortSignal):Promise<unknown>;stats():unknown}>|undefined;
export declare const closeOwnerFactsFarmV1:(workspaceRoot:string)=>void;

export declare function ownerFactsHeavyV1(workspaceRoot:string,request:Readonly<Record<string,unknown>>,options?:{environment?:Record<string,string|undefined>;signal?:AbortSignal;spawn?:Function;module?:string;reserve?:Function}):Promise<{facts:unknown;rows:readonly unknown[]}>;
export declare const closeOwnerHeavyFarmV1:(root:string)=>void;
export declare const ownerHeavyStateV1:(root:string)=>{active:number;peak:number;children:number}|undefined;
export declare function discoverOwnerOrderedV1<T>(input:{priorRows:number;heavyRows:number;heavy:((why:"rows"|"farm-ended")=>Promise<T>)|undefined;farm:(()=>Promise<T>)|undefined;parent:()=>Promise<T>;aborted:()=>boolean;report:(event:{place:"heavy"|"farm";why?:string;error:unknown})=>void}):Promise<T>;

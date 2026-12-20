type Port=Readonly<{run(program:string,args:readonly string[],input?:string):{status:number|null;stdout:string;message:string}}>;
type Request=Readonly<{image:string;mount?:string;device?:string;deviceAttachedByCaller?:boolean;force?:"never"|"direct"|"always"}>;
export function listDiskImagesV1(port?:Port):readonly Readonly<{image:string;mounts:readonly string[];devices:readonly string[];entities:readonly Readonly<{device:string;mount?:string}>[]}>[]|undefined;
export function detachDiskImageV1(request:Request,port?:Port):Readonly<{detached:true}|{detached:false;reason:string;message:string}>;
export function imageDetachRefusalTextV1(reason:string):string;

export function isProtectedDiskImageV1(path:string):boolean;

export function detachUnmountedDiskImageAsyncV1(request:Readonly<{image:string;device:string;verify:()=>Promise<void>;check?:()=>void}>,ports:Readonly<{run(program:string,args:readonly string[]):Promise<{status:number|null;stdout?:string;message?:string}>;list?:()=>Promise<readonly Readonly<{image:string;devices:readonly string[];mounts:readonly string[]}>[]|undefined>}>,real?:(path:string)=>string):Promise<Readonly<{detached:boolean;forced:boolean;reason?:string;status?:number|null;message?:string}>>;

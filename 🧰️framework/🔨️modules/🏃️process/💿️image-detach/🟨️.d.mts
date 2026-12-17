type Port=Readonly<{run(program:string,args:readonly string[],input?:string):{status:number|null;stdout:string;message:string}}>;
type Request=Readonly<{image:string;mount?:string;device?:string;deviceAttachedByCaller?:boolean;force?:"never"|"direct"|"always"}>;
export function listDiskImagesV1(port?:Port):readonly Readonly<{image:string;mounts:readonly string[];devices:readonly string[];entities:readonly Readonly<{device:string;mount?:string}>[]}>[]|undefined;
export function detachDiskImageV1(request:Request,port?:Port):Readonly<{detached:true}|{detached:false;reason:string;message:string}>;
export function imageDetachRefusalTextV1(reason:string):string;

export function isProtectedDiskImageV1(path:string):boolean;

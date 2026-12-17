import {randomBytes} from "node:crypto";
import {constants,closeSync,existsSync,fstatSync,lstatSync,mkdirSync,openSync,readFileSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {acquireQueuedResourceLease,checkResourceLeaseControl,requireMaterializedPathV1,type LeaseWait,type ResourceLeaseControl} from "../../../../🔒️leases/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

declare const admissionBrand:unique symbol;
export type CargoTargetAdmissionV1=Readonly<{[admissionBrand]:true}>;
type AdmissionScopeV1={live:boolean;control:ResourceLeaseControl;signal:AbortSignal;buildDirectory:string;targetDirectory:string;fresh:boolean};
const admissions=new WeakMap<CargoTargetAdmissionV1,AdmissionScopeV1>();
/** 🪪️ Reads only the live target namespace admission issued to this exact control. */
export function requireCargoTargetAdmissionV1(token:CargoTargetAdmissionV1,control:ResourceLeaseControl):Readonly<{buildDirectory:string;targetDirectory:string;fresh:boolean}>{const scope=admissions.get(token);if(!scope?.live||scope.control!==control)throw Error("Actual live Cargo target admission required");scope.signal.throwIfAborted();checkResourceLeaseControl(control);return Object.freeze({buildDirectory:scope.buildDirectory,targetDirectory:scope.targetDirectory,fresh:scope.fresh});}
export type CargoTargetAdmissionCallbackV1=(token:CargoTargetAdmissionV1,control:ResourceLeaseControl)=>void|Promise<void>;

/** 🎯️ Binds one physical Cargo output directory to its immutable compiler store before shared writers begin. */
export async function bindCargoTargetStoreV1(options:Readonly<{directory:string;buildDirectory:string;targetDirectory:string;signal:AbortSignal;control?:ResourceLeaseControl;onWait?:(progress:LeaseWait)=>void|Promise<void>;admit?:CargoTargetAdmissionCallbackV1}>):Promise<void>{
    const check=()=>{options.signal.throwIfAborted();if(options.control)checkResourceLeaseControl(options.control)};
    const protocol=schema.definitions.Protocol.const,receipt=requireMaterializedPathV1(join(options.targetDirectory,protocol.receipt)),canonical=JSON.stringify({version:1,buildDirectory:options.buildDirectory,targetDirectory:options.targetDirectory})+"\n";
    const lease=await acquireQueuedResourceLease({directory:options.directory,resource:JSON.stringify([protocol.namespace,options.targetDirectory]),mode:"exclusive",owner:randomBytes(16).toString("base64url"),signal:options.signal,control:options.control,onWait:options.onWait});
    try{
        check();let fresh=false;if(existsSync(options.targetDirectory)){const stat=lstatSync(options.targetDirectory);if(!stat.isDirectory()||stat.isSymbolicLink())throw Error("Cargo target directory is not a physical owner")}else{mkdirSync(dirname(options.targetDirectory),{recursive:true});mkdirSync(options.targetDirectory);fresh=true;}check();
        if(!existsSync(receipt)){
            const temporary=requireMaterializedPathV1(join(options.targetDirectory,".c-"+randomBytes(4).toString("hex")));
            try{writeFileSync(temporary,canonical,{flag:"wx",mode:0o600});check();if(existsSync(receipt))throw Error("Cargo target store receipt changed during its original admission");renameSync(temporary,receipt)}finally{rmSync(temporary,{force:true})}
        }
        const stat=lstatSync(receipt);if(!stat.isFile()||stat.isSymbolicLink()||stat.nlink!==1||stat.size>protocol.maximumReceiptBytes)throw Error("Cargo target store receipt is not an immutable physical owner");
        const descriptor=openSync(receipt,constants.O_RDONLY|(constants.O_NOFOLLOW??0));
        try{const current=fstatSync(descriptor);if(current.dev!==stat.dev||current.ino!==stat.ino||current.size!==stat.size||current.nlink!==1||readFileSync(descriptor,"utf8")!==canonical)throw Error("Cargo target belongs to a different compiler store")}finally{closeSync(descriptor)}
        check();if(options.admit){if(!options.control)throw Error("Issued Cargo target admission control required");const token=Object.freeze({}) as CargoTargetAdmissionV1,scope:AdmissionScopeV1={live:true,control:options.control,signal:options.signal,buildDirectory:options.buildDirectory,targetDirectory:options.targetDirectory,fresh};admissions.set(token,scope);try{await options.admit(token,options.control);check();}finally{scope.live=false;}}
    }finally{lease.release()}
}

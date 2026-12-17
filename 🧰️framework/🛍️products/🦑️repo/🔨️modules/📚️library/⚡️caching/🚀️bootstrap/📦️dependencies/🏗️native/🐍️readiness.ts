import {randomBytes} from "node:crypto";
import {closeSync,constants,fsyncSync,lstatSync,openSync,readFileSync,renameSync,unlinkSync,writeFileSync} from "node:fs";
import {basename,join} from "node:path";
import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {requireResourceLeaseWriterProofV1,resourceLeasePathV1,type ResourceLeaseControl,type ResourceLeaseWriterProofV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {compilerStateResourceV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🗃️state/🟦️.ts";
import {requireNativeStoragePathV1} from "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import schema from "./🐍️readiness.schema.json" with {type:"json"};

export type PythonReadyReceiptV1=Readonly<{version:1;project:string;key:string;manifestSha256:string;lockSha256:string;host:string;interpreterSha256:string;interpreterVersion:string}>;
/** 🧾️ Requires the closed identity of one successfully synchronized environment. */
export function pythonReadyReceiptV1(value:unknown):PythonReadyReceiptV1{if(validateJsonSchemaSubset(schema.definitions.Ready,value,schema).length)throw Error("Closed Python ready receipt required");return Object.freeze({...value as PythonReadyReceiptV1});}

/** 🧬️ Matches every recorded identity of a prepared environment. */
export function pythonReadyMatchesV1(value:unknown,expected:PythonReadyReceiptV1):boolean{try{const a=pythonReadyReceiptV1(value),b=pythonReadyReceiptV1(expected);return a.version===b.version&&a.project===b.project&&a.key===b.key&&a.manifestSha256===b.manifestSha256&&a.lockSha256===b.lockSha256&&a.host===b.host&&a.interpreterSha256===b.interpreterSha256&&a.interpreterVersion===b.interpreterVersion;}catch{return false;}}

/** 🔒️ Changes readiness only under the exact original project writer. */
export function pythonReadyWriterV1(input:Readonly<{storageRoot:string;directory:string;project:string;key:string;leaseDirectory:string;proof:ResourceLeaseWriterProofV1;control:ResourceLeaseControl}>):Readonly<{invalidate():void;publish(value:PythonReadyReceiptV1):void}>{
 const resource=compilerStateResourceV1(join(input.storageRoot,"python","projects",input.project)),binding={directory:input.leaseDirectory,resource,path:resourceLeasePathV1(input.leaseDirectory,resource)},path=join(input.directory,schema.definitions.Protocol.const.file);
 const check=()=>{requireResourceLeaseWriterProofV1(input.proof,binding,input.control);requireNativeStoragePathV1(input.storageRoot,input.directory);if(basename(input.directory)!==input.key)throw Error("Exact keyed Python environment required");};
 const directory=()=>{check();const row=lstatSync(input.directory,{throwIfNoEntry:false});if(row&&(!row.isDirectory()||row.isSymbolicLink()))throw Error("Physical Python environment directory required");return row;};
 const flush=()=>{if(process.platform!=="win32"){const fd=openSync(input.directory,constants.O_RDONLY|(constants.O_DIRECTORY??0)|(constants.O_NOFOLLOW??0));try{fsyncSync(fd);}finally{closeSync(fd);}}};
 return Object.freeze({invalidate:()=>{if(!directory())return;const row=lstatSync(path,{throwIfNoEntry:false});if(!row)return;if(!row.isFile()||row.isSymbolicLink()||row.nlink!==1||row.size>schema.definitions.Protocol.const.maximumBytes)throw Error("Original Python ready receipt required");const old=pythonReadyReceiptV1(JSON.parse(readFileSync(path,"utf8")));if(old.project!==input.project||old.key!==input.key)throw Error("Original Python ready project required");check();unlinkSync(path);flush();check();},publish:(value:PythonReadyReceiptV1)=>{const ready=pythonReadyReceiptV1(value);if(ready.project!==input.project||ready.key!==input.key||!directory()||lstatSync(path,{throwIfNoEntry:false}))throw Error("Empty exact Python readiness slot required");const bytes=Buffer.from(JSON.stringify(ready)+"\n");if(bytes.length>schema.definitions.Protocol.const.maximumBytes)throw Error("Bounded Python ready receipt required");const temporary=join(input.directory,".semio-ready-"+randomBytes(8).toString("hex")+".tmp"),fd=openSync(temporary,constants.O_WRONLY|constants.O_CREAT|constants.O_EXCL|(constants.O_NOFOLLOW??0),0o600);let exists=true;try{try{writeFileSync(fd,bytes);fsyncSync(fd);}finally{closeSync(fd);}check();if(lstatSync(path,{throwIfNoEntry:false}))throw Error("Python ready slot changed");renameSync(temporary,path);exists=false;try{flush();check();}catch(error){try{unlinkSync(path);flush();}catch(cleanup){throw new AggregateError([error,cleanup],"Python readiness publication and cleanup failed");}throw error;}}finally{if(exists)try{unlinkSync(temporary);}catch{}}}});
}

import{machinePathV1}from"../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import{createIssuedResourceControlV1}from"../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {randomBytes,createHash} from "node:crypto";
import {join} from "node:path";
import {mkdir,open,opendir,rename,rm,lstat,readFile} from "node:fs/promises";
import type {ScriptInvocation} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {acquireResourceLease,type ResourceLeaseControl} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {preparePersistentPhysicalLockV1,type PhysicalLockBackendV1} from "../../../../../../🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";
import {requireNativeStoragePathV1} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {withRepositoryCacheStoreV1} from "../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import policy from "./🔣️policy.json" with {type:"json"};

/** 📊️ Admits a compact declared JSON report name before any filesystem operation. */
export function repositoryBuildReportNameV1(value:string):string{if(validateJsonSchemaSubset(schema,value).length)throw Error("Declared build report name required");return value;}
/** 📌️ Retains complete immutable report bytes and original fixed backing through consumption. */
export interface RepositoryBuildReportV1{readonly path:string;readonly digest:string;recheck():Promise<void>}

/** 📝️ Publishes finite JSON under exclusive custody, then retains its original reader callback. */
export async function withRepositoryBuildReportV1<T>(workspace:string,name:string,value:unknown,invocation:ScriptInvocation,body:(artifact:RepositoryBuildReportV1)=>Promise<T>,control?:ResourceLeaseControl):Promise<T>{
 name=repositoryBuildReportNameV1(name);const encoded=JSON.stringify(value,null,2);if(encoded===undefined)throw Error("JSON build report value required");const bytes=encoded+"\n";if(validateJsonSchemaSubset(schema.definitions.Policy,policy).length||Buffer.byteLength(bytes)>policy.maximumReportBytes)throw Error("Build report exceeds16MiB limit");
 return withRepositoryCacheStoreV1(workspace,"diagnostics",invocation,control??createIssuedResourceControlV1(invocation,"cache:store-entry",0),async store=>{
  const {directory:reports,resource,writerFile,busy,maximumDirectoryEntries}=schema.definitions.Publication.const;
  const directory=requireNativeStoragePathV1(store.root,join(store.root,reports)),path=requireNativeStoragePathV1(store.root,join(directory,name));
  const leases=machinePathV1(workspace,".cache/b/l/m/data"),writer=await acquireResourceLease({directory:leases,resource,mode:"exclusive",signal:store.control.signal,control:store.control});
  let physical:PhysicalLockBackendV1|undefined,temporary:string|undefined,prepared=false;
  try{
   await store.recheck();
   const lock=preparePersistentPhysicalLockV1(requireNativeStoragePathV1(store.root,join(store.root,writerFile)));
   physical=lock;
   if(!lock.tryLock("exclusive"))throw Error(busy.en+" / "+busy.de);
   lock.verify();
   await mkdir(directory,{recursive:true});
   const original=await lstat(directory);
   if(!original.isDirectory()||original.isSymbolicLink())throw Error("Physical report directory required");
   const rows:{path:string;bytes:number;stamp:number}[]=[],stale:string[]=[];
   let entries=0;
   for await(const {name} of await opendir(directory)){
    if(entries++===maximumDirectoryEntries)throw Error("Original retained build report required");
    const file=requireNativeStoragePathV1(store.root,join(directory,name)),status=await lstat(file);
    if(!status.isFile()||status.isSymbolicLink()||status.nlink!==1||status.size>policy.maximumReportBytes)throw Error("Original retained build report required");
    if(/~[a-f0-9]{8}$/u.test(name)){repositoryBuildReportNameV1(name.slice(0,-9));stale.push(file);continue;}
    repositoryBuildReportNameV1(name);
    if(file!==path)rows.push({path:file,bytes:status.blocks*512,stamp:status.mtimeMs});
   }
   temporary=requireNativeStoragePathV1(store.root,path+"~"+randomBytes(4).toString("hex"));
   const file=await open(temporary,"wx");prepared=true;
   try{await file.writeFile(bytes);await file.sync();}finally{await file.close();}
   for(const file of stale){await store.recheck();lock.verify();await rm(file);}
   let retained=rows.reduce((sum,row)=>sum+row.bytes,0)+Math.ceil(Buffer.byteLength(bytes)/1048576)*1048576,reports=rows.length+1;
   for(const row of rows.sort((a,b)=>a.stamp-b.stamp||a.path.localeCompare(b.path))){
    if(retained<=policy.maximumRetainedBytes&&reports<=policy.maximumReports)break;
    await store.recheck();lock.verify();await rm(row.path);retained-=row.bytes;reports--;
   }
   await store.recheck();lock.verify();await rename(temporary,path);prepared=false;
   const parent=await open(directory,"r");try{await parent.sync();}finally{await parent.close();}

   let live=true;
   const digest=createHash("sha256").update(bytes).digest("hex"),identity=await lstat(path,{bigint:true}),recheck=async()=>{
    if(!live)throw Error("Original report callback released");
    await store.recheck();lock.verify();
    const current=await lstat(requireNativeStoragePathV1(store.root,path),{bigint:true});
    if(!current.isFile()||current.isSymbolicLink()||current.nlink!==1n||["dev","ino","size","mtimeNs","ctimeNs"].some(key=>identity[key as keyof typeof identity]!==current[key as keyof typeof current])||createHash("sha256").update(await readFile(path)).digest("hex")!==digest)throw Error("Original report bytes changed");
   };
   try{await recheck();const result=await body(Object.freeze({path,digest,recheck}));await recheck();return result;}finally{live=false;}
  }finally{
   try{if(prepared&&temporary!==undefined)await rm(temporary,{force:true});}
   finally{try{physical?.close();}finally{writer.release();}}
  }
 });
}

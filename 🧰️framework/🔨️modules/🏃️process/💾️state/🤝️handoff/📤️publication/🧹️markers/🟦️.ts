import{createHash}from"node:crypto";
import{lstat,unlink}from"node:fs/promises";
import{dirname,resolve}from"node:path";
import{checkResourceLeaseControl,requireMaterializedPathV1,type ResourceLeaseControl}from"../../../../🔒️leases/🟦️.ts";
import{requireNativeImageMetadataV1,type NativeImageMetadataV1}from"../../../../📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🧾️metadata/🟦️.ts";
import{readPersistentStateRecordV1,syncPersistentDirectoryV1}from"../../../🧾️records/🟦️.ts";

type Marker=Readonly<{path:string;sha256:string|null}>;
/** 🧹️ Retires only exact named handoff records while the caller retains their State writer. */
export async function retirePersistentStateTransferMarkersV1(records:readonly Marker[],control:ResourceLeaseControl,metadata:NativeImageMetadataV1,check:()=>void):Promise<void>{
 if(!Array.isArray(records)||!records.length||typeof check!=="function")throw Error("Exact State marker retirement required");
 const paths=new Set<string>(),directories=new Set<string>();
 for(const row of records){if(!row||Object.keys(row).sort().join(",")!=="path,sha256"||typeof row.path!=="string"||resolve(row.path)!==row.path||requireMaterializedPathV1(row.path)!==row.path||row.sha256!==null&&(typeof row.sha256!=="string"||!/^[a-f0-9]{64}$/u.test(row.sha256))||paths.has(row.path))throw Error("Closed unique State marker claim required");paths.add(row.path);directories.add(dirname(row.path));}
 const authorize=(directory:string)=>{checkResourceLeaseControl(control);check();requireNativeImageMetadataV1(metadata,directory,control);checkResourceLeaseControl(control);};
 const observe=async(row:Marker)=>{const directory=dirname(row.path);authorize(directory);let before;try{before=await lstat(row.path,{bigint:true});}catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;}const bytes=await readPersistentStateRecordV1(row.path,control);authorize(directory);if(!bytes){if(before)throw Error("State marker disappeared during observation");return undefined;}if(!before||row.sha256===null||createHash("sha256").update(bytes).digest("hex")!==row.sha256)throw Error("Foreign State marker retained");const stat=await lstat(row.path,{bigint:true});authorize(directory);if(!stat.isFile()||stat.isSymbolicLink()||stat.nlink!==1n||stat.size!==BigInt(bytes.length)||stat.dev!==before.dev||stat.ino!==before.ino||stat.size!==before.size||stat.mtimeNs!==before.mtimeNs||stat.ctimeNs!==before.ctimeNs||stat.nlink!==before.nlink)throw Error("Exact single-linked State marker required");return stat;};
 const absent=async(path:string)=>{authorize(dirname(path));if(await readPersistentStateRecordV1(path,control))throw Error("Unknown pending State marker retained");authorize(dirname(path));};
 for(const row of records){await observe(row);if(!row.path.endsWith(".new")&&!paths.has(row.path+".new"))await absent(row.path+".new");}
 for(const row of records){const before=await observe(row);if(!before)continue;if(!row.path.endsWith(".new")&&!paths.has(row.path+".new"))await absent(row.path+".new");const now=await lstat(row.path,{bigint:true});authorize(dirname(row.path));if(!now.isFile()||now.isSymbolicLink()||now.nlink!==1n||now.dev!==before.dev||now.ino!==before.ino||now.size!==before.size||now.mtimeNs!==before.mtimeNs||now.ctimeNs!==before.ctimeNs)throw Error("State marker identity changed");await unlink(row.path);authorize(dirname(row.path));if(await readPersistentStateRecordV1(row.path,control))throw Error("Retired State marker reappeared");}
 for(const directory of directories){authorize(directory);await syncPersistentDirectoryV1(directory,control,metadata);authorize(directory);}
}

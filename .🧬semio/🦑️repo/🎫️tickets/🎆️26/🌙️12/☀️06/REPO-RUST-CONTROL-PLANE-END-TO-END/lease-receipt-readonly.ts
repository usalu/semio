import {lstatSync,readlinkSync,realpathSync} from "node:fs";
import {join,resolve,relative} from "node:path";
import {pathToFileURL} from "node:url";

const [root,repo,processRoot]=process.argv.slice(2);
const load=path=>import(pathToFileURL(join(root,path)).href);
const native=join(processRoot,"📦️artifacts/🏗️native-build/💾️storage");
const [{repositoryCacheControlDirectoryV1,repositoryPartitionBaseDirectoryV1}, {readPartitionReceiptBytesV1}, directoryApi,fenceApi,bounded,budgetPolicy]=await Promise.all([
 load(join(repo,"⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts")),
 load(join(repo,"⚡️caching/💾️storage/🔒️enforcement/📦️budget/📌️receipt/🟦️.ts")),
 load(join(native,"📁️directory/🟦️.ts")),
 load(join(processRoot,"🔒️leases/📦️namespace/🚧️fence/🟦️.ts")),
 load(join(native,"📄️retirement-file/🟦️.ts")),
 load(join(repo,"⚡️caching/💾️storage/🔒️enforcement/📦️budget/🔣️policy.json")),
]);
const result=body=>{try{return {status:"ok",value:body()};}catch(error){return {status:"refused",reason:error.message.split("\n")[0]};}};
const control=repositoryCacheControlDirectoryV1(root);
for(const id of ["leases","dependencies"]){
 const partition=repositoryPartitionBaseDirectoryV1(root,id),layout=directoryApi.nativeDirectoryLayoutV1(partition);
 const declared=budgetPolicy.default.partitions[id];
 const anchor=result(()=>{const row=directoryApi.readNativeDirectoryAnchorFileV1(partition);return {filesystemBytes:row.filesystemBytes,maximumPhysicalBytes:row.maximumPhysicalBytes,caseFold:row.caseFold??null};});
 const receipt=result(()=>{
  const {bytes}=bounded.readNativeImageRetirementFileV1(layout.receipt,4096),row=JSON.parse(bytes.toString("utf8")),file=lstatSync(layout.anchor);
  return {version:row.version,platform:row.platform,filesystemBytes:row.filesystemBytes,maximumPhysicalBytes:row.maximumPhysicalBytes,pinned:readPartitionReceiptBytesV1(partition),
   deviceMatches:row.dev===file.dev,inodeMatches:row.ino===file.ino,sizeMatches:row.size===file.size};
 });
 const facts=Object.fromEntries(["anchor","receipt","root","volume"].map(key=>[key,result(()=>{const row=lstatSync(layout[key]);return {regular:row.isFile(),directory:row.isDirectory(),symlink:row.isSymbolicLink()};})]));
 const state=result(()=>directoryApi.observeNativeDirectoryStateV1(partition)),mapping=result(()=>Boolean(directoryApi.nativeDirectoryMappingV1(partition)));
 const fence=id==="leases"?result(()=>{fenceApi.requireResourceLeaseNamespaceOpenV1({directory:control,partition});return "open";}):undefined;
 console.log(JSON.stringify({id,partition:relative(root,partition),control:relative(root,control),declaredBytes:declared.capacityBytes,anchor,receipt,facts,state,mapping,fence}));
}
for(const label of ["@semio-tech/process","typescript","ajv"]){
 const link=join(root,"node_modules",label),named=result(()=>{const entry=lstatSync(link);return {symlink:entry.isSymbolicLink(),target:entry.isSymbolicLink()?relative(root,resolve(link,"..",readlinkSync(link))):null};});
 console.log(JSON.stringify({label,named,available:result(()=>({path:relative(root,realpathSync(link))}))}));
}

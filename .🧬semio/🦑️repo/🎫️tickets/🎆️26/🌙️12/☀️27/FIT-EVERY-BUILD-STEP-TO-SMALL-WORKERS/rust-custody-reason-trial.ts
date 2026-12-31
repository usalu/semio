/** 🔎️ Trial: which reason the Rust compiler custody gives in a private repository, without a receipt at `r` and on a born folder `r`, with `l` as a folder and as an image. It attaches one small disk image of its own and never touches the checkout's partitions. usage: bun rust-custody-reason-trial.ts <built graph-store-custody-interop> */
import {spawnSync} from "node:child_process";
import {mkdirSync} from "node:fs";
import {dirname,join} from "node:path";
import {createIssuedResourceControlV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {openNativePlatformStorageV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🟦️.ts";
import {acquireResourceLease} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {privateRepositoryWorkspaceV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🧫️private-repository/🟦️.ts";
import {repositoryPartitionBaseDirectoryV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts";
import {openRepositoryCachePartitionV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/🟦️.ts";
import {repositoryLeaseDirectoryV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts";

const program=process.argv[2];
if(program===undefined)throw new Error("give the built program / Gib das gebaute Programm an");
const ask=(root:string):string=>{const run=spawnSync(program,["compiler-partition",join(root,".cache","b")],{encoding:"utf8",timeout:60_000});return run.status===0?run.stdout.trim():`exit ${run.status}: ${run.stderr.trim().slice(-300)}`;};
const GIB=1024**3;

for(const lease of ["directory-partition","mounted-image"] as const){
 const workspace=await privateRepositoryWorkspaceV1();
 await workspace.invoke(async invocation=>{
  const control=()=>createIssuedResourceControlV1(invocation,"cache:custody-reason",0),leaseDirectory=repositoryLeaseDirectoryV1(workspace.root);
  mkdirSync(leaseDirectory,{recursive:true});
  const bear=async(id:"leases"|"rust",capacityBytes:number,backend:"directory-partition"|"mounted-image")=>{const directory=repositoryPartitionBaseDirectoryV1(workspace.root,id);mkdirSync(dirname(directory),{recursive:true});const image=await openNativePlatformStorageV1({directory,leaseDirectory,filesystemBytes:capacityBytes-1048576,maximumPhysicalBytes:capacityBytes,control:control()},{platform:process.platform,backend});await image.close();};
  await bear("leases",67108864,lease);
  const leases=await openRepositoryCachePartitionV1(workspace.root,"leases",control());
  try{(await acquireResourceLease({directory:leaseDirectory,resource:"custody-reason",mode:"shared",signal:invocation.control.signal,control:control(),timeoutMs:10_000})).release();
   console.log(JSON.stringify({l:lease,r:"none",reason:ask(workspace.root)}));
   await bear("rust",48*GIB,"directory-partition");
   console.log(JSON.stringify({l:lease,r:"born folder",reason:ask(workspace.root)}));
  }finally{await leases.close();}
 },{owner:"custody-reason-trial",maximumElapsedMilliseconds:120000});
}

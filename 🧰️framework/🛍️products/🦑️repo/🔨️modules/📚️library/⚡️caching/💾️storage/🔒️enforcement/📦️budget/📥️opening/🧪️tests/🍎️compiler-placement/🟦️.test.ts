import assert from "node:assert/strict";
import {lstatSync,readFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {test} from "node:test";
import ts from "typescript";
import rows from "./🔣️.json" with {type:"json"};

const source=ts.createSourceFile("opening.ts",readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true);
const owner=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="openRepositoryCachePartitionAttemptV1");
assert(owner);
const sourceBody=ts.transpileModule(owner.getText(source).replace(/^export /u,""),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;

for(const row of rows)test(row.id,async()=>{
 const workspace=join(process.cwd(),"virtual-workspace"),directory=join(workspace,"compiler-volume","r"),root=join(directory,"m"),leaseRoot=join(workspace,"leases","m"),leaseDirectory=join(leaseRoot,"data");
 const events:string[]=[],control={},physical=row.physicalBytes,filesystem=physical-1048576;
 const lease={root:leaseRoot,recheck:async()=>events.push("lease-recheck"),close:async()=>events.push("lease-close")};
 const image={root,maximumPhysicalBytes:physical,filesystemBytes:filesystem,close:async()=>events.push("image-close")};
 const options={directory,leaseDirectory,filesystemBytes:filesystem,maximumPhysicalBytes:physical,control};
 const ports={
  process:{platform:row.platform},dirname,checkResourceLeaseControl:()=>{},requireRepositoryWorkspaceRootV1:()=>{},
  repositoryCacheBudgetV1:()=>({partitions:{[row.partition]:{directory,capacityBytes:physical,filesystemBytes:filesystem}}}),
  rustPartitionPlacementV1:()=>row.selected?directory:undefined,
  repositoryPartitionBornV1:()=>row.published,RepositoryCacheImageAbsentErrorV1:class extends Error{},
  ambientLeases:{getStore:()=>undefined},repositoryLeaseDirectoryV1:()=>leaseDirectory,
  requireNativeStoragePathV1:(base:string,path:string)=>assert.deepEqual([base,path],[leaseRoot,leaseDirectory]),
  mkdirSync:(path:string)=>events.push(path===dirname(directory)?"parent-created":"lease-directory"),
  lstatSync,hostSpaceBirthFailureV1:()=>false,retireAbandonedBirthV1:()=>{},
  openRemountedExistingNativePlatformImageV1:async(request:unknown)=>{
   events.push("existing");assert.deepEqual(request,options);
   if(!row.active)events.push("remounted");
   return image;
  },
  openNativePlatformStorageV1:async(request:unknown)=>{events.push("create");assert.deepEqual(request,options);return image;},
  restoreCarriedPathsV1:()=>events.push("restore"),closePartition:()=>{},partitionOwners:new WeakMap(),
 };
 const run=Function(...Object.keys(ports),sourceBody+"return openRepositoryCachePartitionAttemptV1;")(...Object.values(ports));
 const opened=run(workspace,row.partition,control,async()=>{events.push("lease-open");return lease;});
 if(row.accepted){const result=await opened;assert.equal(result.root,root);assert.equal(result.maximumPhysicalBytes,physical);}
 else await assert.rejects(opened);
 assert.equal(events.find(event=>event==="existing"||event==="create")??"none",row.route);
 assert.equal(events.includes("lease-open"),row.leaseOpen);
 assert.equal(events.includes("lease-close"),row.leaseClose);
 assert.equal(events.includes("parent-created"),row.parentCreated);
 assert.equal(events.includes("restore"),row.accepted);
 assert.equal(events.includes("remounted"),row.route==="existing"&&!row.active);
});

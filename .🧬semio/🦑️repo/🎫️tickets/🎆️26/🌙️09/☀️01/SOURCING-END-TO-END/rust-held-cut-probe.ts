import {strict as assert} from "node:assert";
import {join,resolve} from "node:path";
import {readFileSync,lstatSync,realpathSync,readdirSync} from "node:fs";
import {withExistingCheckoutSnapshotV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
const workspace="/Users/ueli/Documents/semio",cut="/Users/ueli/.lv/o/3f08/c/5f12a533bfec",digest="5f12a533bfece42248b41697355de5ac01071777a30562b7c2339c2a54aa4047";
assert.equal(resolve(process.cwd()),workspace);
const args=process.argv.slice(2);assert.ok(args.length===1&&(args[0]==="inspect"||args[0]==="reclaim"||args[0]==="mount-existing-rust"),"Exact inspect or reclaim action required");const action=args[0]!;
const cancellation=new AbortController(),stop=()=>cancellation.abort(Error("Interrupted"));process.once("SIGINT",stop);process.once("SIGTERM",stop);
try{await withExistingCheckoutSnapshotV1(workspace,cut,AbortSignal.any([cancellation.signal,AbortSignal.timeout(720000)]),async snapshot=>{
 assert.equal(snapshot.digest,digest);
 const load=(path:string)=>import(join(cut,path));
 const routing=await load("🧰️framework/🔨️modules/🏃️process/🧭️routing/🟦️.ts");
 const entry=await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🚨️policy/🧭️entrypoints/🟦️.ts");
 const issued=await load("🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts");
 const native=await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts");
 const target=await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/📜️script.ts");
 const path=await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts");
 const budget=await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts");
 const platform=await load("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🟦️.ts");
 const contract=await load("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts");
 const retirement=await load("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️whole/🟦️.ts");
 const leases=await load("🧰️framework/🔨️modules/🏃️process/🔒️leases/🟦️.ts");
 class Inspect extends routing.Script{async run(args:string[]){
  assert.deepEqual(args,[]);assert.equal(process.platform,"darwin");const phase=issued.createIssuedResourceControlV1(this.invocation,"cache:reclaim-wait-rust-"+action,600000,cancellation.signal);issued.requireIssuedResourceControlInvocationV1(phase,this.invocation);assert.equal(native.sameCallerCheckoutV1(this.invocation.capabilities,workspace),true);assert.equal(typeof target.runRepositoryRustImageReclaimWaitV1,"function");
  const policyPath="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🔣️policy.json",live=JSON.parse(readFileSync(join(workspace,policyPath),"utf8")),held=JSON.parse(readFileSync(join(cut,policyPath),"utf8"));
  for(const key of ["elastic","reclaim"]) {assert.ok(live[key]&&held[key]);assert.deepEqual(live[key],held[key],"Live and held budget differ: "+key);}
  for(const key of ["rust","leases"]) {assert.ok(live.partitions?.[key]&&held.partitions?.[key]);assert.deepEqual(live.partitions[key],held.partitions[key],"Live and held partition differ: "+key);}
  const image=path.repositoryCachePartitionRootV1(workspace,"rust");assert.equal(image,join(workspace,".cache/b/r/m"));
  const directory=join(workspace,".cache/b/r"),mounted=lstatSync(image).dev!==lstatSync(directory).dev;
  console.log(JSON.stringify({version:1,mode:action,cut:snapshot.digest,owner:this.invocation.policy.owner,workspace,image,issued:true,target:true,policyMatches:true,mounted}));
  if(action==="inspect"){const receipt=join(directory,"image.json"),backing=join(directory,"fixed.dmg"),a=lstatSync(backing,{bigint:true}),b=lstatSync(receipt,{bigint:true});assert.ok(a.isFile()&&!a.isSymbolicLink()&&a.nlink===1n&&b.isFile()&&!b.isSymbolicLink()&&b.nlink===1n);assert.equal(realpathSync(directory),directory);assert.equal(path.repositoryLeaseDirectoryV1(workspace),join(workspace,".cache/b/l/m/data"));contract.requireNativeImagePublicationSettledV1(directory);assert.equal(retirement.nativeRecomputableRetirementPendingV1(directory),false);if(!mounted)assert.deepEqual(readdirSync(image),[]);console.log(JSON.stringify({version:1,mode:"inspect-physical",backingInode:String(a.ino),receiptInode:String(b.ino),publicationSettled:true}));}
  if(action==="reclaim")await target.runRepositoryRustImageReclaimWaitV1({repoRoot:workspace,invocation:this.invocation,control:phase});
  if(action==="mount-existing-rust"){
   assert.equal(mounted,false,"Image must initially be inactive");assert.equal(realpathSync(directory),directory,"Exact physical backing directory required");
   assert.deepEqual(readdirSync(image),[],"Inactive mountpoint must be empty");
   const declaration=budget.repositoryCacheBudgetV1(workspace).partitions.rust,leaseDirectory=path.repositoryLeaseDirectoryV1(workspace);
   assert.equal(declaration.directory,directory);assert.equal(leaseDirectory,join(workspace,".cache/b/l/m/data"));assert.equal(realpathSync(leaseDirectory),leaseDirectory);
   const backing=join(directory,"fixed.dmg"),receipt=join(directory,"image.json"),before=lstatSync(backing,{bigint:true}),beforeReceipt=lstatSync(receipt,{bigint:true}),receiptBytes=readFileSync(receipt);
   assert.ok(before.isFile()&&!before.isSymbolicLink()&&before.nlink===1n&&beforeReceipt.isFile()&&!beforeReceipt.isSymbolicLink()&&beforeReceipt.nlink===1n);
   contract.requireNativeImagePublicationSettledV1(directory);assert.equal(retirement.nativeRecomputableRetirementPendingV1(directory),false);
   const opened=await platform.openExistingNativePlatformImageV1({directory,leaseDirectory,filesystemBytes:declaration.filesystemBytes,maximumPhysicalBytes:declaration.capacityBytes,control:phase},"maintenance");
   try{assert.equal(opened.root,image);await opened.recheck();}finally{await opened.close();}
   const after=lstatSync(backing,{bigint:true}),afterReceipt=lstatSync(receipt,{bigint:true});assert.deepEqual([after.dev,after.ino,after.size],[before.dev,before.ino,before.size]);assert.deepEqual([afterReceipt.dev,afterReceipt.ino,afterReceipt.size],[beforeReceipt.dev,beforeReceipt.ino,beforeReceipt.size]);assert.deepEqual(readFileSync(receipt),receiptBytes);
   contract.requireNativeImagePublicationSettledV1(directory);assert.equal(retirement.nativeRecomputableRetirementPendingV1(directory),false);
   const lease=await leases.acquireResourceLease({directory:leaseDirectory,resource:"native-fixed-image:"+directory,mode:"exclusive",signal:phase.signal,control:phase,timeoutMs:0});try{assert.notEqual(lstatSync(image).dev,lstatSync(directory).dev,"Expected mounted image");}finally{lease.release();}
   console.log(JSON.stringify({version:1,mode:action,workspace,image,mounted:true,closed:true,exclusiveLeaseReacquired:true}));
  }
 }}
 await entry.runWorkspaceScriptMain(new routing.ScriptRouter(workspace,workspace).register(action,Inspect),{argv:[action]});
});}finally{process.removeListener("SIGINT",stop);process.removeListener("SIGTERM",stop);}

/** 🧪️ The supervised try of the self-freeing on a real folder partition of its own (never landed; see ../dependencies-try-plan.md). `mirror.py` lays it and the files of the stage into a mirror at `📦️dependencies/🫧️self-free/🧪️tests/🧪️try.test.ts`. It never calls the sandbox harness, whose start sweeps dead sandboxes. */
import {expect,test} from "bun:test";
import {spawn,spawnSync,type ChildProcess} from "node:child_process";
import {createHash} from "node:crypto";
import {chmodSync,existsSync,lstatSync,mkdirSync,readFileSync,readdirSync,readlinkSync,utimesSync,writeFileSync} from "node:fs";
import {join,sep} from "node:path";
import {withNativeStorageSelectionV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔌️backends/📋️contract/🟦️.ts";
import {openNativePlatformStorageV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🟦️.ts";
import {createIssuedResourceControlV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {repositoryCacheBudgetV1,repositoryPartitionBaseDirectoryV1} from "../../../../💾️storage/🔒️enforcement/📦️budget/🟦️.ts";
import {repositoryLeaseDirectoryV1} from "../../../../💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts";
import {privateRepositoryInvocationV1,requirePrivateRepositoryWorkspaceV1,testCheckoutRootV1} from "../../../../../🧪️testing/🧫️private-repository/📥️invocation/🟦️.ts";
import {adoptAuthoredCargoConfigurationForV1,adoptAuthoredNxConfigurationForV1,adoptBuildOwnerRegistryForV1,adoptCargoProfilePolicySourcesForV1,adoptInstalledNxToolkitIdentityV1,adoptInstalledRustToolchainForV1,adoptTestTaxonomyForV1} from "../../../../../🧪️testing/🧫️private-repository/🧰️adoption/🟦️.ts";
import {writeSandboxOwnerV1} from "../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🏖️sandbox/👤️owner/🟦️.ts";
import {pinHostFreeBytesForSizingV1} from "../../../../💾️storage/🔒️enforcement/📦️budget/📐️elastic/🟦️.ts";
import {openRepositoryCachePartitionV1} from "../../../../💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/🟦️.ts";
import {openDependencyPathsV1} from "../../♻️collection/🟦️.ts";
import {sealConcurrentPointerV1} from "../../🚦️concurrent/🟦️.ts";
import {writeConcurrentPointerV1} from "../../🚦️concurrent/💾️storage/🟦️.ts";
import {withJavascriptDependencyStorageV1} from "../../💾️storage/🟦️.ts";
import {withGrowableJavascriptDependencyStorageV1} from "../../🪴️image-growth/🌿️storage/🟦️.ts";
import {freeJavascriptDependencyPartitionV1} from "../🟦️.ts";

const MIB=1048576,LIMIT=1024*MIB,mine=process.env.SEMIO_TRY_MOUNT!,say=(line:string)=>process.stdout.write("[try] "+line+"\n");
if(!mine||!existsSync(mine))throw Error("SEMIO_TRY_MOUNT must name the mounted image of the try");
process.env.SEMIO_PRIVATE_REPOSITORY_PARENT=mine;delete process.env.SEMIO_PRIVATE_REPOSITORY;process.env.SEMIO_LEASE_REGISTRY_DIRECTORY=join(mine,"registry");
const privateRepository=()=>{
 const root=join(mine,"r000000"),checkout=testCheckoutRootV1();mkdirSync(root);writeSandboxOwnerV1(root);delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;delete process.env.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT;
 requirePrivateRepositoryWorkspaceV1(root);pinHostFreeBytesForSizingV1(40*1024*MIB);
 adoptInstalledRustToolchainForV1(root,checkout);adoptAuthoredNxConfigurationForV1(root,checkout);adoptBuildOwnerRegistryForV1(root,checkout);adoptTestTaxonomyForV1(root,checkout);adoptCargoProfilePolicySourcesForV1(root,checkout);adoptAuthoredCargoConfigurationForV1(root);adoptInstalledNxToolkitIdentityV1(checkout);
 return{root,invoke:privateRepositoryInvocationV1(root)};
};

const manifest=(root:string)=>{const rows:string[]=[];const walk=(path:string,name:string)=>{let row;try{row=lstatSync(path);}catch{return;}if(row.isSymbolicLink())rows.push(name+" -> "+readlinkSync(path));else if(row.isDirectory())for(const child of readdirSync(path).sort())walk(join(path,child),name+"/"+child);else rows.push(name+" "+createHash("sha256").update(readFileSync(path)).digest("hex"));};walk(root,".");return createHash("sha256").update(rows.join("\n")).digest("hex")+" ("+rows.length+" files)";};
const timed=async<T>(label:string,run:()=>Promise<T>):Promise<T>=>{const started=performance.now();try{return await run();}finally{say(label+" "+Math.round(performance.now()-started)+" ms");}};

test("the supervised try",async()=>{
 const repository=privateRepository();
 expect(repository.root.startsWith(mine+sep),"the private repository must lie in the try image: "+repository.root).toBe(true);
 await withNativeStorageSelectionV1({backend:"directory-partition"},()=>repository.invoke(async original=>{
  const control=createIssuedResourceControlV1(original,"try:self-free",0),directory=repositoryPartitionBaseDirectoryV1(repository.root,"dependencies");
  await(await openRepositoryCachePartitionV1(repository.root,"leases",control)).close();
  for(const path of[repository.root,directory,repositoryLeaseDirectoryV1(repository.root)]){say("folder "+path);if(!path.startsWith(mine+sep))throw Error("outside the try image: "+path);}
  mkdirSync(join(directory,".."),{recursive:true});
  await(await openNativePlatformStorageV1({directory,leaseDirectory:repositoryLeaseDirectoryV1(repository.root),filesystemBytes:LIMIT-MIB,maximumPhysicalBytes:LIMIT,control})).close();
  expect(repositoryCacheBudgetV1(repository.root).partitions.dependencies.capacityBytes).toBe(LIMIT);
  let store="";await withJavascriptDependencyStorageV1(repository.root,original,control,async opened=>{store=opened.root;});
  say("store "+store);expect(store.startsWith(mine+sep)).toBe(true);
  const keys={named:"a",unnamed:"b",openFile:"c",workingDirectory:"d",unfinished:"e",abandoned:"f"},at=(letter:string)=>join(store,"j",letter.repeat(20)),past=new Date(Date.now()-10*86400000);
  const generation=(letter:string,mib:number,ready:boolean,old:boolean)=>{const modules=join(at(letter),"node_modules");mkdirSync(modules,{recursive:true});writeFileSync(join(modules,"payload"),Buffer.alloc(mib*MIB,letter.charCodeAt(0)));if(ready)writeFileSync(join(at(letter),"bindings.json"),"{}");if(old)for(const path of[join(modules,"payload"),modules,...ready?[join(at(letter),"bindings.json")]:[],at(letter)])utimesSync(path,past,past);};
  generation(keys.named,100,true,true);generation(keys.unnamed,100,true,true);generation(keys.openFile,100,true,true);generation(keys.workingDirectory,100,true,true);generation(keys.unfinished,100,false,false);generation(keys.abandoned,100,false,true);
  writeConcurrentPointerV1(store,sealConcurrentPointerV1(null,".",keys.named.repeat(64),Date.now(),100*MIB));
  mkdirSync(join(store,"bun-cache"),{recursive:true});writeFileSync(join(store,"bun-cache","payload"),Buffer.alloc(480*MIB,1));
  const children:ChildProcess[]=[spawn("/usr/bin/tail",["-f",join(at(keys.openFile),"node_modules","payload")],{cwd:mine,stdio:"ignore"}),spawn("sleep",["1500"],{cwd:join(at(keys.workingDirectory),"node_modules"),stdio:"ignore"})];
  try{
   const protectedKeys=[keys.named,keys.openFile,keys.workingDirectory,keys.unfinished],before=Object.fromEntries(protectedKeys.map(letter=>[letter,manifest(at(letter))]));
   for(const letter of Object.values(keys))say("before "+letter+" "+manifest(at(letter)));
   await expect(withJavascriptDependencyStorageV1(repository.root,original,control,async()=>{})).rejects.toThrow(/capacity exceeded/iu);say("phase 0: refused without the wrapper, as on g1-m06");
   for(let run=0;run<5;run++)await timed("lsof",async()=>openDependencyPathsV1());
   const install=(letter:string)=>withGrowableJavascriptDependencyStorageV1(repository.root,original,control,async opened=>{const modules=join(opened.root,"j",letter.repeat(20),"node_modules");mkdirSync(modules,{recursive:true});writeFileSync(join(modules,"payload"),"installed");},{language:"en"});
   await timed("phase A: free and install",()=>install("1"));
   expect(existsSync(at(keys.unnamed))).toBe(false);expect(existsSync(at(keys.abandoned))).toBe(false);expect(existsSync(at("1"))).toBe(true);
   for(const letter of protectedKeys)expect(manifest(at(letter)),letter).toBe(before[letter]!);
   say("phase A: kept "+readdirSync(join(store,"j")).sort().map(name=>name[0]).join(" ")+", package cache "+(existsSync(join(store,"bun-cache"))?"kept":"removed"));
   for(let run=0;run<5;run++)await timed("check with room, few files",()=>freeJavascriptDependencyPartitionV1(repository.root,original,control,{language:"en"}));
   mkdirSync(join(store,"many"),{recursive:true});for(let index=0;index<30000;index++){if(index%1000===0)mkdirSync(join(store,"many",String(index/1000)));writeFileSync(join(store,"many",String(Math.floor(index/1000)),String(index)),"x");}
   for(let run=0;run<5;run++)await timed("check with room, 30000 more files",()=>freeJavascriptDependencyPartitionV1(repository.root,original,control,{language:"en"}));
   const locked=join(at(keys.abandoned),"node_modules","payload");generation(keys.abandoned,1,false,true);chmodSync(locked,0);
   await timed("phase C file",()=>freeJavascriptDependencyPartitionV1(repository.root,original,control,{language:"en",needBytes:LIMIT}));expect(existsSync(locked)).toBe(true);
   chmodSync(locked,0o600);chmodSync(join(at(keys.abandoned),"node_modules"),0);
   await timed("phase C folder",async()=>{try{await install("2");say("phase C folder: the install went on");}catch(error){say("phase C folder: "+String(error).slice(0,600));}});
   chmodSync(join(at(keys.abandoned),"node_modules"),0o700);expect(existsSync(locked)).toBe(true);
   writeFileSync(join(at(keys.named),"node_modules","more"),Buffer.alloc(900*MIB,2));const needed=manifest(at(keys.named));
   await timed("phase B",async()=>{await expect(install("3")).rejects.toThrow(/capacity exceeded/iu);});
   expect(manifest(at(keys.named))).toBe(needed);expect(existsSync(at("3"))).toBe(false);
   for(const letter of[keys.openFile,keys.workingDirectory])expect(manifest(at(letter)),letter).toBe(before[letter]!);
  }finally{for(const child of children){say("end own child "+child.pid);child.kill();}for(const letter of Object.values(keys))try{chmodSync(join(at(letter),"node_modules"),0o700);}catch{}}
 },{owner:"try-self-free",maximumElapsedMilliseconds:1400000}));
},1500000);

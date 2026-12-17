import{detachTestMountV1}from"../../../../../../../💿️image-detach/🧪️tests/🧰️helper/🟦️.ts";
import {hermeticScratchRootV1} from "../../../../../../../🧪️testing/🧰️toolchain/🧼️hermetic/🟦️.ts";
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,lstatSync,mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {open} from "node:fs/promises";
import {declareBuildTestEnvelopeV1,withBuildTestInvocationV1} from "../../../../../../../🧪️testing/📥️invocation/🟦️.ts";
import {acquireResourceLease} from "../../../../../../../🔒️leases/🟦️.ts";
import {createIssuedResourceControlV1} from "../../../../../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import {acquireNativeStorageOwnerV1} from "../../../../🟦️.ts";
import {openNativePlatformStorageV1,requireNativePlatformExistingImageReadV1,withNativePlatformExistingImageReadV1,type NativeExistingImageReadV1,type NativeExistingJournalProofV1} from "../../../../🌐️platform/🟦️.ts";
import {captureNativePersistentStateExistingBackingContentV1,streamNativePersistentStateExistingBackingV1,requireNativePersistentStateExistingBoundBackingV1,withNativePersistentStateExistingDataV1,withNativePersistentStateExistingMountedBoundBackingV1,withNativePersistentStateTaskV1,withNativePersistentStateV1} from "../../../../../../../💾️state/🟦️.ts";
import {persistentStateLayoutV1} from "../../../../../../../💾️state/📋️layout/🟦️.ts";
import fixture from "../📎️existing/🔣️.json" with {type:"json"};

declareBuildTestEnvelopeV1({owner:"test:existing-native-readonly",maximumElapsedMilliseconds:180000,capabilities:{artifacts:true}});

test.skipIf(process.platform!=="darwin")("strict mounted read holds the real image and journal without rewriting them",()=>withBuildTestInvocationV1(async original=>{
 const scratch=realpathSync(mkdtempSync(join(hermeticScratchRootV1("native-build")!,"er-"))),directory=join(scratch,"i"),leaseDirectory=join(scratch,"l"),root=join(directory,"m"),file=join(directory,"fixed.dmg");
 mkdirSync(leaseDirectory);
 const control=createIssuedResourceControlV1(original,"cache:existing-mounted-read",120000);
 const options={directory,leaseDirectory,filesystemBytes:fixture.filesystemBytes,maximumPhysicalBytes:fixture.maximumPhysicalBytes,control};
 const policy={version:1 as const,root,leaseDirectory,capacityBytes:fixture.maximumPhysicalBytes,maximumWorkspaceBytes:fixture.filesystemBytes,maximumArtifactBytes:fixture.filesystemBytes};
 const detach=()=>detachTestMountV1(root);
 const exclusive=()=>acquireResourceLease({directory:leaseDirectory,resource:"native-fixed-image:"+directory,mode:"exclusive",control,signal:control.signal,timeoutMs:0});
 try{
  const born=await openNativePlatformStorageV1(options);
  let chargeId:string;
  try{
   const charge=await acquireNativeStorageOwnerV1({policy,control,port:born.port,owner:fixture.owner,kind:"artifact-publication",bytes:fixture.bytes});
   chargeId=charge.allocation.id;
   writeFileSync(join(root,"owned"),fixture.witness);
  }finally{await born.close();}
  expect(lstatSync(root).dev).not.toBe(lstatSync(file).dev);
  const receiptPath=join(directory,"image.json"),journalPath=join(root,"storage-events.jsonl");
  const receipt=readFileSync(receiptPath),events=readFileSync(journalPath),facts=lstatSync(file);
  const stop=Error("finish strict read"),reads:NativeExistingImageReadV1[]=[];
  await expect(withNativePlatformExistingImageReadV1(options,async read=>{
   reads.push(read);
   requireNativePlatformExistingImageReadV1(read,control);
   expect(read.root).toBe(root);
   expect(read).not.toHaveProperty("port");
   await expect(exclusive().then(lease=>lease.release())).rejects.toThrow();
   let escaped:NativeExistingJournalProofV1|undefined;
   await read.withJournal(policy,control,async(proof,journal,actual)=>{
    escaped=proof;
    const row=journal.state.allocations.find(item=>item.id===chargeId);
    expect(row).toMatchObject({id:chargeId,owner:fixture.owner,kind:"artifact-publication",bytes:fixture.bytes,phase:"committed"});
    for(let turn=0;turn<8;turn++)await read.recheckJournal(proof,actual);
    expect(readFileSync(join(root,"owned"),"utf8")).toBe(fixture.witness);
   });
   await expect(read.recheckJournal(escaped!,control)).rejects.toThrow("Actual retained journal proof required");
   throw stop;
  })).rejects.toBe(stop);
  expect(reads).toHaveLength(1);
  expect(()=>requireNativePlatformExistingImageReadV1(reads[0]!,control)).toThrow("live read-only image");
  const recovered=await exclusive();recovered.release();
  expect(readFileSync(receiptPath)).toEqual(receipt);
  expect(readFileSync(journalPath)).toEqual(events);
  expect(lstatSync(file)).toMatchObject({dev:facts.dev,ino:facts.ino,size:facts.size});
  const detached=detach();expect(detached.status,detached.stderr).toBe(0);
  expect(lstatSync(root).dev).toBe(lstatSync(file).dev);
  expect(readFileSync(receiptPath)).toEqual(receipt);
 }finally{
  if(existsSync(root)&&existsSync(file)&&lstatSync(root).dev!==lstatSync(file).dev)expect(detach().status).toBe(0);
  rmSync(scratch,{recursive:true,force:true});
 }
}),150000);

test.skipIf(process.platform!=="darwin")("strict mounted State holds the real Products and child journals together",()=>withBuildTestInvocationV1(async invocation=>{
 const scratch=realpathSync(mkdtempSync(join(hermeticScratchRootV1("native-build")!,"es-"))),directory=join(scratch,"i"),leaseDirectory=join(scratch,"l"),root=join(directory,"m"),file=join(directory,"fixed.dmg");
 mkdirSync(leaseDirectory);
 const control=createIssuedResourceControlV1(invocation,"cache:existing-mounted-state",140000);
 const filesystemBytes=1536*1024*1024,maximumPhysicalBytes=filesystemBytes+1024*1024;
 const options={directory,leaseDirectory,filesystemBytes,maximumPhysicalBytes,control};
 const parentPolicy={version:1 as const,root,leaseDirectory,capacityBytes:maximumPhysicalBytes,maximumWorkspaceBytes:filesystemBytes,maximumArtifactBytes:filesystemBytes};
 const layout=persistentStateLayoutV1(root),childBacking=join(layout.directory,"fixed.dmg");
 const detach=(mount:string,backing:string)=>{
  if(!existsSync(mount)||!existsSync(backing)||lstatSync(mount).dev===lstatSync(backing).dev)return;
  const result=detachTestMountV1(mount);
  expect(result.status,result.stderr).toBe(0);
 };
 try{
  const owner=await openNativePlatformStorageV1(options);
  let seedPath:string|undefined;
  try{
   await withNativePersistentStateV1({parent:owner,parentPolicy,invocation,control},(scope,actual)=>withNativePersistentStateTaskV1(scope,invocation,actual,async data=>{
    seedPath=join(data.directory,"proof");
    writeFileSync(seedPath,fixture.witness);
   }));
  }finally{await owner.close();}
  const seed=seedPath;
  if(!seed)throw Error("Private State fixture required");
  const journalFiles=[join(root,"storage-events.jsonl"),join(layout.root,"storage-events.jsonl")],before=journalFiles.map(p=>readFileSync(p));
  await withNativePlatformExistingImageReadV1(options,async read=>{
   await withNativePersistentStateExistingMountedBoundBackingV1({read,parentPolicy,invocation,control},async(proof,actual)=>{
    await requireNativePersistentStateExistingBoundBackingV1(proof,read,invocation,actual);
   });
   await withNativePersistentStateExistingDataV1({read,parentPolicy,invocation,control},async(data,actual)=>{
    expect(join(data.directory,"proof")).toBe(seed);
    expect(readFileSync(join(data.directory,"proof"),"utf8")).toBe(fixture.witness);
    await data.recheck(actual);
    const python="import hashlib,json,os,stat,sys\nr,p=sys.argv[1:]\nb=open(p,'rb').read()\na=[dict(path='',kind='directory',mode=stat.S_IMODE(os.lstat(r).st_mode)),dict(path='proof',kind='file',mode=stat.S_IMODE(os.lstat(p).st_mode),bytes=str(len(b)),sha256=hashlib.sha256(b).hexdigest())]\nprint(hashlib.sha256(''.join(json.dumps(x,separators=(',',':'))+'\\n' for x in a).encode()).hexdigest())";
    const reference=spawnSync("repo",["tools","exec","--light","python","--","-c",python,data.directory,seed],{encoding:"utf8"});
    expect(reference.status,reference.stderr).toBe(0);
    expect(await data.captureContents(actual)).toMatchObject({sha256:reference.stdout.trim(),files:1,directories:1,bytes:String(Buffer.byteLength(fixture.witness))});
   });
  });
  expect(journalFiles.map(p=>readFileSync(p))).toEqual(before);
  detach(layout.root,childBacking);
  const python="import hashlib,sys\nh=hashlib.sha256()\nwith open(sys.argv[1],'rb') as f:\n for block in iter(lambda:f.read(1048576),b''): h.update(block)\nprint(h.hexdigest())";
  const reference=spawnSync("repo",["tools","exec","--light","python","--","-c",python,childBacking],{encoding:"utf8"});
  expect(reference.status,reference.stderr).toBe(0);
  await withNativePlatformExistingImageReadV1(options,async read=>{
   const captured=await captureNativePersistentStateExistingBackingContentV1({read,parentPolicy,invocation,control});
   expect(captured).toMatchObject({sha256:reference.stdout.trim(),byteLength:lstatSync(childBacking).size});
   const stage=join(scratch,"state-backing.partial"),target=await open(stage,"wx");
   try{
    const staged=await streamNativePersistentStateExistingBackingV1({read,parentPolicy,invocation,control},async(bytes,position)=>{
     for(let written=0;written<bytes.length;){const row=await target.write(bytes,written,bytes.length-written,position+written);if(!row.bytesWritten)throw Error("Private State stage write stalled");written+=row.bytesWritten;}
    });
    expect(staged).toEqual(captured);
    await target.sync();
   }finally{await target.close();}
   const copy=spawnSync("repo",["tools","exec","--light","python","--","-c",python,stage],{encoding:"utf8"});
   expect(copy.status,copy.stderr).toBe(0);expect(copy.stdout.trim()).toBe(reference.stdout.trim());
  });
  expect(lstatSync(layout.root).dev).toBe(lstatSync(childBacking).dev);
 }finally{
  detach(layout.root,childBacking);
  detach(root,file);
  rmSync(scratch,{recursive:true,force:true});
 }
}),170000);

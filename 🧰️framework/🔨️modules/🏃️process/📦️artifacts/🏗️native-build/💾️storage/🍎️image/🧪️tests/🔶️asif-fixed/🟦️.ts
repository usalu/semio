/** 🔶️ Real-hardware canary: a fixed image born by the real creator on a supported host is ASIF, user-owned, case-sensitive, returns deleted blocks while mounted after a trim, and keeps one identity across writes. @see ../../🪪️backing/🧬️schema/🔣️.json */
import{afterAll,beforeAll,expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{existsSync,mkdtempSync,readFileSync,rmSync,statSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{scriptCompilerAdmissionControlV1}from"../../../../../../🏗️build/🎟️capacity/🟦️.ts";
import{receiveScriptProcessInvocation,type ScriptInvocation}from"../../../../../../📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import{createNativeImageDarwinKickPortV1,kickNativeImageV1}from"../../👟️kick/🟦️.ts";
import{nativeImageBackingFormatOfFileV1,nativeImageBackingFormatPolicyV1,nativeImageBackingMatchesReceiptV1,nativeImageBackingReceiptFieldsV1}from"../../../🪪️backing/🟦️.ts";
import{nativeImageIsAsifFileV1}from"../../🪶️sparse/🔶️asif/🟦️.ts";
import{withNativeImageStorageV1}from"../../🟦️.ts";
import imageFixture from"../🧫️fixtures/🔣️.json" with{type:"json"};
let original:ScriptInvocation|undefined,release=()=>{},work:Promise<void>|undefined,ready=()=>{};const received=new Promise<void>(done=>ready=done),closed=new Promise<void>(done=>release=done);
beforeAll(async()=>{work=receiveScriptProcessInvocation(process.env,async invocation=>{original=invocation;ready();await closed;});void work.catch(()=>{});await received;});
afterAll(async()=>{release();await work;});
const asifHost=process.platform==="darwin"&&nativeImageBackingFormatPolicyV1()==="asif";
test.skipIf(!asifHost)("empirical canary: a fixed image born by the real creator is ASIF, user-owned, case-sensitive, identity-stable across writes, and returns deleted blocks while mounted",async()=>{
 const root=mkdtempSync(join(tmpdir(),"asif-fixed-")),directory=join(root,"i");
 const run=(program:string,args:readonly string[])=>{const row=spawnSync(program,[...args],{encoding:"utf8"});if(row.status!==0)throw Error(program+" "+args.join(" ")+": "+row.stderr+row.stdout);return Promise.resolve(row.stdout);};
 try{
  {
   if(!original)throw Error("Actual received canary Original required");
   const control=scriptCompilerAdmissionControlV1(original,"image:asif-fixed:body",90000);
   await withNativeImageStorageV1({...imageFixture.image,filesystemBytes:imageFixture.shared.filesystemBytes,maximumPhysicalBytes:imageFixture.shared.maximumPhysicalBytes,directory,leaseDirectory:join(root,"leases"),control},async(image)=>{
    const format=nativeImageBackingFormatOfFileV1(image.image),sizeBefore=statSync(image.image).size,receipt={version:1,...nativeImageBackingReceiptFieldsV1(format,sizeBefore)},matches=()=>nativeImageBackingMatchesReceiptV1(receipt,{path:image.image,size:statSync(image.image).size});
    expect(format).toBe("asif");expect(nativeImageIsAsifFileV1(image.image)).toBe(true);expect(receipt.format).toBe("asif");expect("size"in receipt).toBe(false);expect(matches()).toBe(true);
    expect(statSync(image.root).uid).toBe(process.getuid!());
    writeFileSync(join(image.root,"CaseA"),"a");writeFileSync(join(image.root,"casea"),"b");expect(readFileSync(join(image.root,"CaseA"),"utf8")).toBe("a");
    const blocks=()=>statSync(image.image).blocks*512,fileName=join(image.root,"canary.bin");
    writeFileSync(fileName,Buffer.alloc(16*1048576,7));const written=blocks();expect(matches()).toBe(true);rmSync(fileName);
    const outcome=await kickNativeImageV1(createNativeImageDarwinKickPortV1({image:image.image,mountPoint:image.root,run}),{check:()=>{}});
    expect(statSync(image.image).size).not.toBe(sizeBefore);expect(outcome.afterBytes).toBeLessThan(written);expect(existsSync(fileName)).toBe(false);expect(matches()).toBe(true);
   });
  }
 }finally{rmSync(root,{recursive:true,force:true});}
},180000);

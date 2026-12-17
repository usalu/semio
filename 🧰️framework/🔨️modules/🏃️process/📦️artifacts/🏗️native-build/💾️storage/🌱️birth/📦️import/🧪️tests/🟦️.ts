import {hermeticScratchRootV1} from "../../../../../../🧪️testing/🧰️toolchain/🧼️hermetic/🟦️.ts";
import{expect,test}from"bun:test";
import{existsSync,linkSync,lstatSync,mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync}from"node:fs";
import{join}from"node:path";
import{tmpdir}from"node:os";
import{createHash}from"node:crypto";
import{createIssuedResourceControlV1}from"../../../../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import{declareBuildTestEnvelopeV1,withBuildTestInvocationV1}from"../../../../../../🧪️testing/📥️invocation/🟦️.ts";
import{acquireQueuedResourceLease,captureResourceLeaseWriterProofV1}from"../../../../../../🔒️leases/🟦️.ts";
import{installVerifiedNativeBackingV1}from"../🟦️.ts";

declareBuildTestEnvelopeV1({owner:"test:native-verified-backing-import",maximumElapsedMilliseconds:45000,capabilities:{artifacts:true}});

test("Native import resumes both same-inode paths and refuses foreign backing",()=>withBuildTestInvocationV1(async invocation=>{
 const scratch=realpathSync(mkdtempSync(join(hermeticScratchRootV1("native-build")??tmpdir(),"native-import-")));
 const leaseDirectory=join(scratch,"lease"),directory=join(scratch,"child"),stage=join(scratch,"stage"),destination=join(directory,"fixed.dir"),resource="native-fixed-image:"+directory;
 mkdirSync(leaseDirectory);mkdirSync(directory);
 const bytes=Buffer.from("exact verified backing"),control=createIssuedResourceControlV1(invocation,"cache:native-import",35000);
 const lease=await acquireQueuedResourceLease({directory:leaseDirectory,resource,mode:"exclusive",owner:"test-native-import",signal:control.signal,control});
 try{
  writeFileSync(stage,bytes);
  const original=lstatSync(stage,{bigint:true});
  const claim={version:1,sha256:createHash("sha256").update(bytes).digest("hex"),byteLength:bytes.length,dev:String(original.dev),ino:String(original.ino),mtimeNs:String(original.mtimeNs)};
  const writer=captureResourceLeaseWriterProofV1(lease,leaseDirectory,resource,control);
  const request={root:scratch,stage,directory,leaseDirectory,claim,writer,control};
  let interrupt=true;
  const authorize=()=>{if(interrupt&&existsSync(stage)&&existsSync(destination))throw Error("interrupted after link");};
  await expect(installVerifiedNativeBackingV1(request,authorize)).rejects.toThrow("interrupted after link");
  expect(lstatSync(stage,{bigint:true}).nlink).toBe(2n);
  expect(lstatSync(destination,{bigint:true}).ino).toBe(original.ino);
  interrupt=false;
  await expect(installVerifiedNativeBackingV1(request,authorize)).resolves.toBeUndefined();
  expect(existsSync(stage)).toBe(false);expect(readFileSync(destination)).toEqual(bytes);
  expect(lstatSync(destination,{bigint:true}).ino).toBe(original.ino);
  await expect(installVerifiedNativeBackingV1(request,authorize)).resolves.toBeUndefined();
  linkSync(destination,stage);
  const extra=join(scratch,"unexpected");linkSync(destination,extra);
  await expect(installVerifiedNativeBackingV1(request,authorize)).rejects.toThrow();
  expect(existsSync(stage)).toBe(true);
  rmSync(extra);rmSync(destination);writeFileSync(destination,"foreign");
  await expect(installVerifiedNativeBackingV1(request,authorize)).rejects.toThrow();
  expect(readFileSync(destination,"utf8")).toBe("foreign");
  expect(existsSync(stage)).toBe(true);
 }finally{lease.release();rmSync(scratch,{recursive:true,force:true});}
}),42000);

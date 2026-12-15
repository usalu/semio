import {hermeticScratchRootV1} from "../../../../../../../🧪️testing/🧰️toolchain/🧼️hermetic/🟦️.ts";
import{expect,test}from"bun:test";
import{mkdtempSync,mkdirSync,readFileSync,rmSync,writeFileSync,lstatSync}from"node:fs";
import{join}from"node:path";
import Ajv from"ajv";
import{acquireResourceLease,captureResourceLeaseWriterProofV1}from"../../../../../../../🔒️leases/🟦️.ts";
import{createIssuedResourceControlV1}from"../../../../../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import{declareBuildTestEnvelopeV1,withBuildTestInvocationV1}from"../../../../../../../🧪️testing/📥️invocation/🟦️.ts";
import imageSchema from"../../../../🧬️schema/🔣️.json" with{type:"json"};
import mountSchema from"../../../../🌐️platform/📋️contract/📂️mount/🧬️schema/🔣️.json" with{type:"json"};
import fixture from"./🔣️.json" with{type:"json"};
import{publishPersistentNativeReceiptV1}from"../🟦️.ts";
declareBuildTestEnvelopeV1({owner:"test:native-receipt-publication",maximumElapsedMilliseconds:300000,capabilities:{artifacts:true}});
test("receipt publication resumes exact prefixes and refuses foreign data under real writer custody",()=>withBuildTestInvocationV1(async invocation=>{
 const validator=new Ajv({strict:false});validator.addSchema(mountSchema);expect(validator.validate({...imageSchema,$ref:"#/definitions/ImageReceipt"},fixture.receipt)).toBe(true);
 const scratch=mkdtempSync(join(hermeticScratchRootV1("native-build")!,"receipt-")),leases=join(scratch,"leases");mkdirSync(leases);const control=createIssuedResourceControlV1(invocation,"test:native-receipt",60000),bytes=Buffer.from(JSON.stringify(fixture.receipt)+"\n");
 try{for(const row of fixture.cases){const directory=join(scratch,row.id);mkdirSync(directory);const file=join(directory,"image.json"),resource="native-fixed-image:"+directory,lease=await acquireResourceLease({directory:leases,resource,mode:"exclusive",signal:control.signal,control});try{const proof=captureResourceLeaseWriterProofV1(lease,leases,resource,control);let before:Buffer|undefined;if(row.initial!=="absent"){before=row.initial==="prefix"?bytes.subarray(0,17):row.initial==="complete"?bytes:Buffer.from("foreign");writeFileSync(file,before);}const inode=before?lstatSync(file).ino:undefined;let checks=0;const input={directory,leaseDirectory:leases,proof,control,bytes,checkParent:()=>{checks++;}};if(row.accepted){publishPersistentNativeReceiptV1(input);expect(readFileSync(file)).toEqual(bytes);if(inode!==undefined)expect(lstatSync(file).ino).toBe(inode);expect(checks).toBeGreaterThan(1);expect(()=>publishPersistentNativeReceiptV1({...input,checkParent:()=>{throw Error("parent refused");}})).toThrow("parent refused");}else{expect(()=>publishPersistentNativeReceiptV1(input)).toThrow("Foreign Native receipt retained");expect(readFileSync(file).equals(before!)).toBe(true);}}finally{lease.release();}}}finally{rmSync(scratch,{recursive:true,force:true});}
}));

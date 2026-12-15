/** 🪪️ Tests for the format-keyed identity of a fixed native image backing. */
import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{mkdtempSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import Ajv from"ajv";
import fixture from"./🔣️.json"with{type:"json"};
import schema from"../🧬️schema/🔣️.json"with{type:"json"};
import{nativeImageBackingFormatOfFileV1,nativeImageBackingIdentitySizeV1,nativeImageBackingFormatPolicyV1,nativeImageBackingMatchesReceiptV1,nativeImageBackingRebirthDueV1,nativeImageBackingReceiptFieldsV1,nativeImageBackingSizeAdmittedV1}from"../🟦️.ts";
const oracle=()=>{const run=spawnSync("/usr/bin/python3",["-I",join(import.meta.dir,"🐍️.py")],{input:JSON.stringify(fixture),encoding:"utf8"});expect(run.status,run.stderr).toBe(0);return JSON.parse(run.stdout)as{sizes:boolean[];matches:boolean[];policies:string[];rebirths:boolean[];receipts:Record<string,unknown>[]};};
test("the size identity of every fixture equals the independent Python model: raw keeps its exact bytes, ASIF never depends on its file size",()=>{
 const expected=oracle().sizes,validate=new Ajv({strict:false}).compile({...schema.definitions.Case,definitions:schema.definitions});
 fixture.sizes.forEach((row,index)=>{
  expect(validate({...row,admitted:expected[index]}),JSON.stringify(row)).toBe(true);
  expect(nativeImageBackingSizeAdmittedV1({format:row.format,...row.declaredSize===null?{}:{size:row.declaredSize}},row.actualSize),JSON.stringify(row)).toBe(expected[index]!);
 });
 expect(nativeImageBackingSizeAdmittedV1({format:"raw",size:5n},5n)).toBe(true);
});
test("the policy asks ASIF exactly where the platform gate admits it, and a differing declared format is the rebirth event",()=>{
 const expected=oracle();
 fixture.policies.forEach((row,index)=>expect(nativeImageBackingFormatPolicyV1(row.platform,row.darwinMajor)).toBe(expected.policies[index]!));
 fixture.rebirths.forEach((row,index)=>expect(nativeImageBackingRebirthDueV1(row.declared??undefined,row.policy as "raw"|"asif")).toBe(expected.rebirths[index]!));
 fixture.receipts.forEach((row,index)=>expect(nativeImageBackingReceiptFieldsV1(row.format as "raw"|"asif",row.size)).toEqual(expected.receipts[index]!));
});
test("an image file matches its receipt exactly when header, declared format and size agree, an absent format meaning raw",()=>{
 const expected=oracle().matches,directory=mkdtempSync(join(tmpdir(),"backing-match-"));
 try{
  fixture.matches.forEach((row,index)=>{
   const path=join(directory,"image-"+index);writeFileSync(path,row.file==="asif"?Buffer.from("shdw\x00\x00\x00\x01"):Buffer.alloc(16));
   expect(nativeImageBackingMatchesReceiptV1(row.receipt,{path,size:row.fileSize}),JSON.stringify(row)).toBe(expected[index]!);
  });
 }finally{rmSync(directory,{recursive:true,force:true});}
});
test("the format of an existing file is its header, whatever the file is called",()=>{
 const directory=mkdtempSync(join(tmpdir(),"backing-format-"));
 try{
  writeFileSync(join(directory,"fixed.dmg"),Buffer.from("shdw\x00\x00\x00\x01"));writeFileSync(join(directory,"raw.asif"),Buffer.alloc(16));
  expect(nativeImageBackingFormatOfFileV1(join(directory,"fixed.dmg"))).toBe("asif");expect(nativeImageBackingFormatOfFileV1(join(directory,"raw.asif"))).toBe("raw");expect(nativeImageBackingFormatOfFileV1(join(directory,"gone"))).toBe("raw");
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("the identity size of a backing in use is exact for raw and constant for ASIF, so a stamp stays stable while the container grows",()=>{
 expect(nativeImageBackingIdentitySizeV1("raw",1048576)).toBe(1048576n);
 expect(nativeImageBackingIdentitySizeV1("asif",1048576)).toBe(0n);expect(nativeImageBackingIdentitySizeV1("asif",986710016n)).toBe(nativeImageBackingIdentitySizeV1("asif",4096));
});

import {test,expect} from "bun:test";
import * as receipt from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧾️receipt/🟦️.ts";
import {CurrentPhysicalOwnerV1} from "../../../../../../../🧰️framework/🔨️modules/📁️filesystem/🧾️observation/📁️current/🟦️.ts";
import {mkdtemp,writeFile,rm} from "node:fs/promises";
import {join,resolve} from "node:path";

test("funded per-file continuations retain original cancellation and operation deadline",()=>{
 let now=0,remaining=100,cancelled=false,progress=0;
 const original=receipt.cargoProvenancePhysicalControlV1({clock:()=>now,deadlineMs:10,remainingMs:()=>remaining,cancelled:()=>cancelled,onProgress:()=>{progress++;}});
 const continued=(receipt as any).continueCargoProvenancePhysicalControlV1;
 expect(typeof continued).toBe("function");
 now=11;expect(original.remainingMs()).toBeLessThanOrEqual(0);
 const first=continued(original);expect(first.remainingMs()).toBeGreaterThan(0);
 first.onProgress({phase:"read",bytes:0,totalBytes:0,work:1});expect(progress).toBe(1);
 now=22;expect(first.remainingMs()).toBeLessThanOrEqual(0);
 const second=continued(original);remaining=0;expect(second.remainingMs()).toBeLessThanOrEqual(0);
 remaining=100;cancelled=true;expect(second.cancelled()).toBe(true);
 expect(()=>continued({...original})).toThrow();
});

test("structural continuation rechecks original directory facts under fresh authority",async()=>{
 const root=await mkdtemp(join(resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️02/VERIFY-EVERY-FEATURE-END-TO-END/🗑️generated"),"structure-"));let now=0;
 try{
  await writeFile(join(root,"one"),"a");const original=receipt.cargoProvenancePhysicalControlV1({clock:()=>now,deadlineMs:10,cancelled:()=>false,remainingMs:()=>1000,onProgress:()=>{}}),owner=new CurrentPhysicalOwnerV1(root,original);
  await owner.directoryEntries(root);now=11;expect(original.remainingMs()).toBeLessThanOrEqual(0);
  expect(typeof (owner as any).recheckStructureContinuedV1).toBe("function");
  await (owner as any).recheckStructureContinuedV1(receipt.continueCargoProvenancePhysicalControlV1(original));
  await writeFile(join(root,"two"),"b");
  await expect((owner as any).recheckStructureContinuedV1(receipt.continueCargoProvenancePhysicalControlV1(original))).rejects.toThrow();
 }finally{await rm(root,{recursive:true,force:true});}
});

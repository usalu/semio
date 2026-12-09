import {expect,test} from "bun:test";
import Ajv from "ajv";
import {mkdtempSync,mkdirSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {captureCheckoutSnapshotV1,checkoutSnapshotProtocolV1,verifyCheckoutSnapshotV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./schema-contract.json" with {type:"json"};

test("snapshot policy and captured receipt match the language-neutral contract",()=>{
 const definitions=schema.definitions as Record<string,any>;
 const reuse=definitions.ReusePolicy.const,verification=definitions.VerificationPolicy.const;
 expect(reuse.lockDirectory).toMatch(/^\.[^/\\]+$/u);
 for(const value of [reuse.lockWaitMilliseconds,reuse.candidateLimit,verification.maximumBatchFiles,verification.maximumPendingBatches,verification.maximumLocalBatchFiles])expect(Number.isSafeInteger(value)&&value>0).toBe(true);
 expect(reuse.maximumReceiptBytes).toBeGreaterThanOrEqual(fixture.minimumReceiptBytes);
 expect(reuse.maximumRowsBytes).toBeGreaterThanOrEqual(fixture.minimumRowsBytes);
 const validate=new Ajv({strict:false}).compile({definitions,$ref:"#/definitions/Receipt"});
 expect(validate(fixture.receipt)).toBe(true);
 expect(validate({...fixture.receipt,selection:{...fixture.receipt.selection,unexpected:true}})).toBe(false);
 expect(validate({...fixture.receipt,selection:{entries:[],omitGeneratedOutputLinks:"false"}})).toBe(false);
});

test("captured selection validates and observer concurrency respects the declared bound",async()=>{
 const scratch=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"sc-")),root=join(scratch,"w"),state=join(scratch,"s");
 try{
  mkdirSync(root);writeFileSync(join(root,"src"),"abc");
  const snapshot=await captureCheckoutSnapshotV1({workspace:root,state,environment:{SEMIO_LAND_CACHE:join(scratch,"base")},entries:["src"],readOnly:false,retention:{minimumFreeBytes:0}});
  const receipt=JSON.parse(readFileSync(join(snapshot.root,checkoutSnapshotProtocolV1().receiptName),"utf8"));
  const validate=new Ajv({strict:false}).compile({definitions:schema.definitions,$ref:"#/definitions/Receipt"});
  expect(validate(receipt)).toBe(true);
  expect(receipt.selection).toEqual(fixture.receipt.selection);
  const observer={maximumFiles:1,pendingBatches:schema.definitions.VerificationPolicy.const.maximumPendingBatches,read:async()=>undefined};
  expect((await verifyCheckoutSnapshotV1(snapshot.root,{fileObserver:observer})).ok).toBe(true);
  await expect(verifyCheckoutSnapshotV1(snapshot.root,{fileObserver:{...observer,pendingBatches:observer.pendingBatches+1}})).rejects.toThrow("bounded-checkout-byte-observation-required");
 }finally{rmSync(scratch,{recursive:true,force:true});}
});

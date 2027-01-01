import {expect,test} from "bun:test";
import Ajv from "ajv";
import {createHash} from "node:crypto";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};
import {browserArtifactRecordV1} from "../🟦️.ts";

test("published browser generation has a bounded interoperable receipt",()=>{
 const encoded=browserArtifactRecordV1(fixture.generation),record=JSON.parse(encoded),validate=new Ajv().compile(schema);
 expect(validate(record)).toBe(true);expect(record.browserArtifact).toEqual({version:1,...fixture.generation});
 expect(createHash("sha256").update(fixture.source).digest("hex")).toBe(record.browserArtifact.files[0].sha256);
 expect(validate({...record,browserArtifact:{...record.browserArtifact,version:2}})).toBe(false);
});

test("the native observer records admitted optimized and omitted receipts only after completion", async () => {
 const {browserModulePublicationReportV1}=await import("../../../../../../🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️browser-describe/🟦️.ts");
 const {admitTranspileReceiptV1}=await import("../../../../🔌️plugin/🌐️browser-bundle/🏗️materialization/🧾️transpile-receipt/🟦️.ts");
 const receiptFixture=(await import("../../../../🔌️plugin/🌐️browser-bundle/🏗️materialization/🧾️transpile-receipt/🧫️fixtures/🔣️.json",{with:{type:"json"}})).default;
 const validate=new Ajv().compile(schema);
 for(const optimization of ["applied","omitted"] as const){
  const receipt=structuredClone(receiptFixture);
  receipt.optimization=optimization;
  if(optimization==="omitted")receipt.optimized=[];
  const data=JSON.stringify(admitTranspileReceiptV1(receipt))+"\n";
  const generation={path:"/products/browser/modules/draw",owner:"browser-module:draw",files:[{path:"🧾️transpile.json",bytes:Buffer.byteLength(data),sha256:createHash("sha256").update(data).digest("hex")}]};
  const output:string[]=[];
  await browserModulePublicationReportV1(async observe=>{await observe(generation as never,{} as never);},100000,async text=>{output.push(text)});
  expect(output).toHaveLength(1);
  const record=JSON.parse(output[0]!);
  expect(validate(record)).toBe(true);
  expect(record.browserArtifact.files[0]).toEqual(generation.files[0]);
 }
 const output:string[]=[];
 await expect(browserModulePublicationReportV1(async observe=>{await observe(fixture.generation as never,{} as never);throw Error("later settlement failed")},100000,async text=>{output.push(text)})).rejects.toThrow("later settlement failed");
 expect(output).toEqual([]);
});

/** 🧪️ Resumable base64 custody, split boundaries, and independent system-codec parity. */
import {test,expect} from "bun:test";
import Ajv from "ajv";
import fixture from "../🧫️fixtures/encode-cursor.json";
import schema from "../🧫️fixtures/encode-cursor.schema.json";
import contract from "../../🧬️schema/🔣️.json";
import {Base64EncodeCursor,base64StandardEncode} from "../../🟦️.ts";
import {Base64EncodeCursor as PublicCursor,Base64EncodeWork,Base64EncodedBytes} from "../../📦️packages/🟦️typescript/🟦️.ts";

test("the public package exposes the owned encoder implementations",()=>{
 expect(PublicCursor).toBe(Base64EncodeCursor);
 expect(typeof Base64EncodeWork).toBe("function");
 expect(typeof Base64EncodedBytes).toBe("function");
});

test("base64 encode cursor honors grants and withholds partial output",()=>{
 expect(new Ajv({strict:true}).compile(schema)(fixture)).toBe(true);
 for(const length of fixture.lengths)for(const work of fixture.grants){
  const source=Uint8Array.from({length},(_,i)=>(i*73+length*19)&255),before=source.slice(),expected=Buffer.from(source).toString("base64");
  const cursor=new Base64EncodeCursor(source,expected.length);
  expect(cursor.takeOutput()).toBeNull();
  if(expected.length){const denied=cursor.advance({workUnits:work,copyBytes:4,capacityBytes:expected.length-1});expect(denied.workUnits).toBe(0);expect(cursor.takeOutput()).toBeNull();}
  let turns=0;while(!cursor.complete){const receipt=cursor.advance({workUnits:work,copyBytes:4*work,capacityBytes:expected.length});expect(receipt.workUnits).toBeLessThanOrEqual(work);expect(receipt.copiedBytes).toBeLessThanOrEqual(4*work);if(++turns>length+2)throw Error("cursor stalled");}
  const actual=cursor.takeOutput();expect(actual).not.toBeNull();expect(new TextDecoder().decode(actual!)).toBe(expected);expect(base64StandardEncode(source)).toBe(expected);expect(source).toEqual(before);expect(cursor.takeOutput()).toBeNull();expect(cursor.withdraw().input).toBe(source);
  const cancelled=new Base64EncodeCursor(source,expected.length);if(length)cancelled.advance({workUnits:1,copyBytes:4,capacityBytes:expected.length});cancelled.cancel();expect(cancelled.takeOutput()).toBeNull();expect(()=>cancelled.advance({workUnits:1,copyBytes:4,capacityBytes:expected.length})).toThrow();expect(cancelled.withdraw().input).toBe(source);
 }
});

test("a refused word resumes without changing input or exposing output",()=>{
 const ajv=new Ajv({strict:true}),grantSchema=ajv.compile(contract.$defs.EncodeGrant),receiptSchema=ajv.compile(contract.$defs.EncodeReceipt);
 const input=Uint8Array.of(102,111,111),cursor=new Base64EncodeCursor(input,4);
 expect(cursor.nextCapacityByteDemand()).toBe(4);
 const grant={workUnits:2,copyBytes:0,capacityBytes:4};expect(grantSchema(grant)).toBe(true);const receipt=cursor.advance(grant);expect(receiptSchema(receipt)).toBe(true);
 expect(receipt).toEqual({workUnits:2,readBytes:2,copiedBytes:0,allocatedCapacityBytes:4});
 expect(cursor.advance({workUnits:1,copyBytes:0,capacityBytes:0}).workUnits).toBe(0);expect(cursor.takeOutput()).toBeNull();
 expect(cursor.advance({workUnits:1,copyBytes:4,capacityBytes:0}).copiedBytes).toBe(4);expect(new TextDecoder().decode(cursor.takeOutput()!)).toBe("Zm9v");expect(cursor.withdraw().input).toBe(input);
 expect(()=>new Base64EncodeCursor(input,3)).toThrow();
});

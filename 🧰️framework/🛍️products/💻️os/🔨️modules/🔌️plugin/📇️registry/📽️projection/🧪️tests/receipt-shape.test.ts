import {test,expect} from "bun:test";
import Ajv from "ajv";
import {createHash} from "node:crypto";
import {catalogGeneratorDigestV1,catalogObservedReceiptCurrentV1} from "../../🧾️catalog-receipt/🟦️.ts";
import rows from "./receipt-shape.json";
import {catalogUnexpectedOutputPathsV1} from "../🟦️.ts";
test("catalog inventory recognises only the root receipt",()=>{
 for(const row of rows){const actual=catalogUnexpectedOutputPathsV1(row.expected,row.actual);expect(actual).toEqual(row.unexpected);expect(new Ajv().validate({const:row.unexpected},actual)).toBe(true);}
});

test("receipt validates generator, output digest and observed inputs",()=>{
 const root=process.cwd(),bytes=new TextEncoder().encode("catalog"),row={path:"a.json",bytes};
 const outputs=createHash("sha256").update(row.path+"\0").update(bytes).update("\0").digest("hex");
 const inputDigest=createHash("sha256").update("source").digest("hex");
 const text=JSON.stringify({version:1,generator:catalogGeneratorDigestV1(root),outputs,inputs:[["text","input.txt",inputDigest]]});
 const view={kind:()=>undefined,entries:()=>[],readText:()=>"source",readBytes:()=>new Uint8Array()};
 expect(catalogObservedReceiptCurrentV1(root,text,[row],view)).toBe(true);
 expect(catalogObservedReceiptCurrentV1(root,text,[row],{...view,readText:()=>"changed"})).toBe(false);
 expect(catalogObservedReceiptCurrentV1(root,text,[{...row,bytes:new TextEncoder().encode("tampered")}],view)).toBe(false);
 expect(catalogObservedReceiptCurrentV1(root,JSON.stringify({...JSON.parse(text),generator:"wrong"}),[row],view)).toBe(false);
});

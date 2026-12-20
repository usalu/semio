import { expect, test } from "bun:test";
import Ajv from "ajv";
import cases from "./🧪️cases.json" with { type: "json" };
import { parseClaimedDownloadMetadata } from "./🟦️.ts";
import { claimedDownloadMetadata } from "../../📦️packages/🟦️typescript/🖼️wire-turn/🟦️.ts";

test("claimed download metadata follows the independent descriptor schema", () => {
 const validate=new Ajv({strict:true}).compile({type:"array",minItems:4,maxItems:4,items:[{type:"string",minLength:1},{type:"string",minLength:1},{const:"semio-claimed-handle-v1"},{type:"integer",minimum:1,maximum:65536}],additionalItems:false});
 for(const row of cases.cases){const value=[row.filename,row.mime,row.format,row.maximum],payload=new TextEncoder().encode(JSON.stringify(value));expect(validate(value)).toBe(row.accepted);if(row.accepted)expect(parseClaimedDownloadMetadata(payload,{operation:17n,generation:0n})).toEqual({filename:row.filename,mimeType:row.mime,data:"17",encoding:`semio-claimed-handle-v1:0:${row.maximum}`,maximumBytes:row.maximum});else expect(()=>parseClaimedDownloadMetadata(payload,{operation:17n,generation:0n})).toThrow();}
 for(const token of [{operation:0n,generation:0n},{operation:1n,generation:-1n},{operation:1n<<64n,generation:0n}])expect(()=>parseClaimedDownloadMetadata(new TextEncoder().encode('["a","b","semio-claimed-handle-v1",1]'),token)).toThrow();
 expect(()=>parseClaimedDownloadMetadata(new Uint8Array([255]),{operation:1n,generation:0n})).toThrow();
});

test("the public result-lane recognizer ignores unrelated payloads and binds claimed downloads", () => {
 const token={operation:17n,generation:0n};
 for(const row of cases.cases){
  const payload=new TextEncoder().encode(JSON.stringify([row.filename,row.mime,row.format,row.maximum]));
  expect(claimedDownloadMetadata(payload,token)).toEqual(row.accepted?parseClaimedDownloadMetadata(payload,token):null);
 }
 expect(claimedDownloadMetadata(new Uint8Array([255]),token)).toBeNull();
});

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
const workspace=process.cwd();
const path="🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/🔖️turn-result/🟦️.ts";
const {unzipSync,strFromU8}=await import(join(workspace,"node_modules/fflate/esm/index.mjs"));
const archive=unzipSync(readFileSync(process.argv[2]));
const source=strFromU8(archive["tree/"+path]);
Bun.plugin({name:"draw-canonical-wire",setup(builder){
  builder.onLoad({filter:new RegExp("^"+RegExp.escape(join(workspace,path))+"$")},()=>({contents:source,loader:"ts"}));
}});
const codec=await import(join(workspace,path));
const {TYPED_OPERATION_PAGE_MAGIC,TYPED_OPERATION_LANE_QUERY_RESULT,typedOperationResult,decodeTypedOperationDownloadOfferV1}=codec;
const operation=0xffff_ffff_ffff_ffffn;
const bytes=new TextEncoder().encode(JSON.stringify(["illustration.svg","image/svg+xml","identity",117]));
function page(lane,payload,target=7){
 const raw=new Uint8Array(TYPED_OPERATION_PAGE_MAGIC.length+30+payload.length);
 raw.set(TYPED_OPERATION_PAGE_MAGIC);
 const view=new DataView(raw.buffer,TYPED_OPERATION_PAGE_MAGIC.length);
 view.setUint32(0,7,true); view.setBigUint64(4,operation,true); view.setBigUint64(12,0n,true);
 view.setUint32(20,41,true); view.setUint8(24,2); view.setUint8(25,lane); view.setUint32(26,payload.length,true);
 raw.set(payload,TYPED_OPERATION_PAGE_MAGIC.length+30);
 return {tag:"send-message",val:{target:{tag:"shell",val:target},payload:raw}};
}
const range=typedOperationResult(page(16,Uint8Array.of(1,2,3)));
assert.equal(TYPED_OPERATION_LANE_QUERY_RESULT,16);
assert.deepEqual(range.token,{receiver:7,operation,generation:0n,sequence:41,attempt:2});
assert.equal(range.lane,16);
assert.deepEqual([...range.payload],[1,2,3]);
assert.throws(()=>typedOperationResult(page(17,bytes)),/lane/u);
assert.throws(()=>typedOperationResult(page(16,bytes,8)),/receiver/u);
const download=typedOperationResult(page(9,bytes));
assert.equal(download.lane,9);
assert.deepEqual(decodeTypedOperationDownloadOfferV1(download.token,download.payload).effect,{
 tag:"download-media-export",val:{filename:"illustration.svg",mimeType:"image/svg+xml",data:operation.toString(),encoding:"semio-segmented-handle-v1:identity"}
});
console.log("8 composed typed-operation codec assertions");

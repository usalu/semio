import { strict as assert } from "node:assert";
import { Blob } from "node:buffer";
import { readFile } from "node:fs/promises";
import { sendOriginalMedia } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🚚️handle-turn-drive/original-media-sender.ts";
const law=JSON.parse(await readFile("/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/💾️media-export-and-natural-files/original-text-source.json","utf8"));
const loan={operationId:"1".repeat(16),generation:"2".repeat(16),instanceId:1,documentId:"note",baseRevision:"3".repeat(64)};
const texts=law.cases.map((row:any)=>"a".repeat(row.prefixLength??0)+row.text);
texts.push(JSON.stringify({...law.evidence,samples:Array.from({length:law.sampleCount},()=>law.sample)}));
for(const text of texts){const blob=new Blob([text]);let total=0;const frames:string[]=[];await sendOriginalMedia(loan,{kind:"text",name:"draft.json",type:"application/json",text},blob.size,async(frame,bytes)=>{frames.push(frame.kind);if(frame.kind==="begin")assert.equal(frame.byteLength,blob.size);if(frame.kind==="page"){assert.ok(bytes && bytes.length<=4096);assert.deepEqual(bytes,new Uint8Array(await blob.slice(total,total+frame.byteLength).arrayBuffer()));total+=bytes.length;}},{signal:new AbortController().signal,current:()=>true,progress:()=>{}});assert.equal(total,blob.size);assert.equal(frames.at(-1),"complete");}
const controller=new AbortController(),frames:string[]=[];await assert.rejects(sendOriginalMedia(loan,{kind:"text",name:"draft.json",type:"application/json",text:"ä".repeat(6000)},12000,async f=>{frames.push(f.kind);if(f.kind==="page")controller.abort();},{signal:controller.signal,current:()=>true,progress:()=>{}}));assert.deepEqual(frames,["begin","page","cancel"]);
const before:string[]=[];await assert.rejects(sendOriginalMedia(loan,{kind:"text",name:"draft.json",type:"application/json",text:"ä".repeat(6000)},11999,async f=>{before.push(f.kind)},{signal:new AbortController().signal,current:()=>true,progress:()=>{}}));assert.deepEqual(before,[]);
const c=new AbortController();const scan=sendOriginalMedia(loan,{kind:"text",name:"draft.json",type:"application/json",text:"x".repeat(200000)},200000,async()=>{}, {signal:c.signal,current:()=>true,progress:()=>{}});c.abort();await assert.rejects(scan);
console.log(texts.length+" text cases, cancellation and limit passed against Blob");

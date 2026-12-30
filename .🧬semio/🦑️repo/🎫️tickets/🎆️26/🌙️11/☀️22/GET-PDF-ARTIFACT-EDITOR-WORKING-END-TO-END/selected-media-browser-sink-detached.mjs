import assert from "node:assert/strict";
import path from "node:path";
import { pathToFileURL } from "node:url";
const root="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/";
const {createBufferedDownloadSink,SEGMENTED_DOWNLOAD_BLOCK_BYTES}=await import(pathToFileURL(path.resolve(root+"📤️SegmentedDownload/🟦️.ts")).href);
const {shellSegmentedDownloadSinkFactory,DOWNLOAD_MEDIA_EXPORT_REVOKE_MS}=await import(pathToFileURL(path.resolve(root+"🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts")).href);
let delivered;const sink=createBufferedDownloadSink("港.pdf","application/pdf",(name,blob)=>{delivered={name,blob}});
const input=new Uint8Array(SEGMENTED_DOWNLOAD_BLOCK_BYTES+3);input[0]=1;input[SEGMENTED_DOWNLOAD_BLOCK_BYTES-1]=2;input[SEGMENTED_DOWNLOAD_BLOCK_BYTES]=3;input[input.length-1]=4;
await sink.write(input.subarray(0,7));await sink.write(input.subarray(7));input.fill(0);await sink.close();assert.equal(delivered.name,"港.pdf");assert.equal(delivered.blob.type,"application/pdf");const bytes=new Uint8Array(await delivered.blob.arrayBuffer());assert.deepEqual([bytes[0],bytes[SEGMENTED_DOWNLOAD_BLOCK_BYTES-1],bytes[SEGMENTED_DOWNLOAD_BLOCK_BYTES],bytes.at(-1)],[1,2,3,4]);
let aborted=false;const stopped=createBufferedDownloadSink("x","application/octet-stream",()=>{aborted=true});await stopped.write(Uint8Array.of(1));await stopped.abort();await assert.rejects(()=>stopped.close());assert.equal(aborted,false);
const events=[];let scheduled;const oldDocument=globalThis.document,oldWindow=globalThis.window,oldCreate=URL.createObjectURL,oldRevoke=URL.revokeObjectURL;
try {
 globalThis.document={body:{appendChild:()=>events.push("append")},createElement:()=>({style:{},click(){events.push("click")},remove(){events.push("remove")}})};
 globalThis.window={setTimeout:(fn,delay)=>{scheduled=fn;events.push(delay)}};URL.createObjectURL=blob=>{events.push(["url",blob.size,blob.type]);return "blob:test"};URL.revokeObjectURL=url=>events.push(["revoke",url]);
 const live=await shellSegmentedDownloadSinkFactory("empty.pdf","application/pdf");await live.close();assert.deepEqual(events,[["url",0,"application/pdf"],"append","click",DOWNLOAD_MEDIA_EXPORT_REVOKE_MS]);scheduled();assert.deepEqual(events.slice(-2),["remove",["revoke","blob:test"]]);
} finally {globalThis.document=oldDocument;globalThis.window=oldWindow;URL.createObjectURL=oldCreate;URL.revokeObjectURL=oldRevoke}
console.log("real Blob sink ordering, snapshot copies, empty delivery, abort and explicit URL cleanup passed");

import assert from "node:assert/strict";
import {createHash} from "node:crypto";
/** 🧾 Binds the immutable checkpoint to the original delivery log and publication evidence. */
export function proveR2CheckpointV1(input:Readonly<{checkpoint:Uint8Array;deliveryLog:string;request:Uint8Array;publicationLog:Uint8Array;publicationRecord:Uint8Array;target:string}>) {
 const sha=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex"),row=JSON.parse(new TextDecoder().decode(input.checkpoint));
 assert.deepEqual(Object.keys(row).sort(),["schema","publicationRun","publicationLogSha256","publicationRecordSha256","cut","requestSha256","target","deliveryArgs"].sort());
 assert.equal(row.schema,"semio.jack.r2-delivery-checkpoint/v1");assert.equal(row.target,input.target);assert.equal(row.requestSha256,sha(input.request));assert.equal(row.publicationLogSha256,sha(input.publicationLog));assert.equal(row.publicationRecordSha256,sha(input.publicationRecord));
 assert.deepEqual(input.deliveryLog.split(/\r?\n/u).filter(line=>line.startsWith("[jack-r2-delivery-checkpoint] ")),["[jack-r2-delivery-checkpoint] "+sha(input.checkpoint)]);
 return row;
}

/** 🚦 Requires the prelaunch barrier and recorded child inventory to exclude a watcher. */
export function proveR2WatcherUnstartedV1(log:string,watcherCommand:string,children:readonly Readonly<{id:string;command:string}>[]){
 assert.deepEqual(log.split(/\r?\n/u).filter(line=>line.startsWith("[jack-r2-watcher-launch] ")),[]);assert.equal(new Set(children.map(row=>row.id)).size,children.length);assert.equal(children.filter(row=>row.command===watcherCommand).length,0,"Original watcher exists");
}

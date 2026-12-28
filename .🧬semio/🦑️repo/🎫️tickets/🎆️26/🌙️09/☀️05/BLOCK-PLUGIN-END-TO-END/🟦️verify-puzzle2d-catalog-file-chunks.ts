import { readFileSync } from "node:fs";
import { dispatchOpenedFiles, importChunkCompletesFileV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🎞️media-import/🟦️.ts";
import { strict as assert } from "node:assert";

const fixture = JSON.parse(readFileSync("✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json", "utf8")).catalogTransfer;
const key = "importCatalog";
const payload = fixture.payload;
assert.deepEqual(JSON.parse(Buffer.from(payload.split(",")[1], "base64").toString("utf8")), fixture.catalog);
const receive = [];
await dispatchOpenedFiles([{name:fixture.filename, contents:payload}],key,false,async (action,args)=>{
    assert.equal(action,key);
    assert.equal(args?.name,fixture.filename);
    receive.push(args);
});
assert.equal(receive.map(args=>args?.payload).join(""),payload);
assert.equal(receive.filter(importChunkCompletesFileV1).length,1);

const blob = "data:application/json;base64," + Buffer.from(JSON.stringify({...fixture.catalog,name:"α".repeat(75_000)})).toString("base64");
const chunks = [];
await dispatchOpenedFiles([{name:fixture.filename,contents:blob}],key,false,async (action,args)=>{
    assert.equal(action,key);
    chunks.push(args);
});
assert.ok(chunks.length > 1);
assert.deepEqual(chunks.map(args=>args?.chunk),chunks.map((_,index)=>index));
assert.equal(chunks.filter(importChunkCompletesFileV1).length,1);
assert.equal(chunks.map(args=>args?.payload).join(""),blob);

const stop = new AbortController();
const canceled = [];
await assert.rejects(dispatchOpenedFiles([{name:fixture.filename,contents:blob}],key,false,async (_action,args)=>{
    canceled.push(args);
    stop.abort();
},stop.signal), {name:"AbortError"});
assert.equal(canceled.length,1);
assert.equal(importChunkCompletesFileV1(canceled[0]),false);
console.log("Catalog picker payload survives the production shell's UTF-8 transfer, chunking and cancellation.");

import {test} from "node:test";
import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {createHash} from "node:crypto";
import {validateOrdinaryInventoryV1, checkOrdinaryStageSourceOnlyV1, UQ_INVENTORY_V1} from "./bim-stage-binding.mjs";

test("ordinary UQ inventory is exact, classified, and source checked", async()=>{
 const bytes=await readFile(new URL("./🗑️generated/uq/inventory.json",import.meta.url));
 const stage=validateOrdinaryInventoryV1(bytes,UQ_INVENTORY_V1);
 assert.equal(stage.files.length,50);
 assert.equal(stage.files.filter(row=>UQ_INVENTORY_V1.classes[row.path]==="host").length,1);
 const source=new Map();
 for(const row of stage.files){const bytes=await readFile(new URL("./🗑️generated/uq/tree/"+row.path,import.meta.url));source.set(row.path,createHash("sha256").update(bytes).digest("hex"));}
 assert.doesNotThrow(()=>checkOrdinaryStageSourceOnlyV1(stage,UQ_INVENTORY_V1,source));
 source.set(stage.files[0].path,"0".repeat(64));
 assert.throws(()=>checkOrdinaryStageSourceOnlyV1(stage,UQ_INVENTORY_V1,source));
 assert.throws(()=>validateOrdinaryInventoryV1(Buffer.concat([bytes,Buffer.from(" ")]),UQ_INVENTORY_V1));
 const host=stage.files.find(row=>UQ_INVENTORY_V1.classes[row.path]==="host");
 source.set(stage.files[0].path,stage.files[0].post); source.set(host.path,"0".repeat(64));
 assert.throws(()=>checkOrdinaryStageSourceOnlyV1(stage,UQ_INVENTORY_V1,source));
 source.set(host.path,host.post);
 assert.throws(()=>checkOrdinaryStageSourceOnlyV1({files:[],inputs:[]},UQ_INVENTORY_V1,source));
 const rows=JSON.parse(bytes);
 for(const mutate of [rows=>{rows[1][0]=rows[0][0]},rows=>{rows[0][0]="../escape"},rows=>{rows[0][2]="bad"}]){
   const changed=structuredClone(rows); mutate(changed); const encoded=Buffer.from(JSON.stringify(changed));
   const contract={...UQ_INVENTORY_V1,inventorySha256:createHash("sha256").update(encoded).digest("hex")};
   assert.throws(()=>validateOrdinaryInventoryV1(encoded,contract));
 }
 const missing={...UQ_INVENTORY_V1.classes}; delete missing[stage.files[0].path];
 assert.throws(()=>validateOrdinaryInventoryV1(bytes,{...UQ_INVENTORY_V1,classes:missing}));
 assert.throws(()=>validateOrdinaryInventoryV1(bytes,{...UQ_INVENTORY_V1,classes:{...UQ_INVENTORY_V1.classes,[stage.files[0].path]:"runtime"}}));
});

import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {join,resolve,sep} from "node:path";
import {pathToFileURL} from "node:url";
import {makeFixture} from "./ifc-earlier-private-label-fixture.ts";
const dir=resolve(process.argv[2]??""),root=resolve(import.meta.dirname,"🗑️generated"),sessionPin=process.argv[3],workerPin=process.argv[4],h=(x:Uint8Array)=>createHash("sha256").update(x).digest("hex");assert.ok(dir.startsWith(root+sep));assert.equal(h(await readFile(join(dir,"edition-session.js"))),sessionPin);assert.equal(h(await readFile(join(dir,"edition-worker.js"))),workerPin);
const {EditionSession}=await import(pathToFileURL(join(dir,"edition-session.js")).href);
for(const edition of ["IFC4","IFC2X3"] as const){
 const source=await makeFixture(edition),product=edition==="IFC4"?30n:17n,s=new EditionSession(edition,new Blob([source])),address={product,set:9002n,relation:9003n,property:9001n},name={kind:"set",id:product,value:"Retained name"},edit={kind:"setPrivateLabel",...address,value:"Changed"};
 try{await s.open({});await s.edit(name,{});let q=await s.readProperties(product,"before",{}),proof=await s.checkPrivateLabel(q.revision,address,"proof",{});assert.equal(proof.value,"Reference A");let change=await s.editPropertyAtRevision(q.revision,edit,{});assert.equal(change.kind,"property");assert.deepEqual(s.draftCommands(),[name,edit]);let bytes=await (await s.save({})).text();assert.ok(bytes.includes("'Retained name'"));assert.ok(bytes.includes("IFCLABEL('Changed')"));await s.edit({kind:"undo"},{});assert.ok((await (await s.save({})).text()).includes("IFCLABEL('Reference A')"));await s.edit({kind:"redo"},{});assert.equal(await (await s.save({})).text(),bytes);s.close();q=await s.readProperties(product,"resumed",{});assert.equal(q.rows.find((row:any)=>row.property===9001n).value.value,"Changed");assert.equal(await (await s.save({})).text(),bytes);assert.deepEqual(s.draftCommands(),[name,edit,{kind:"undo"},{kind:"redo"}]);console.log(JSON.stringify({edition,status:"pass",worker:workerPin,session:sessionPin,revision:q.revision,outputSha256:createHash("sha256").update(bytes).digest("hex")}));}finally{s.close();}
}

/** 🛟 Restores the exact interrupted IFC performance cut before renewed qualification. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {resolve} from "node:path";
import {inspectIfcSourceJournal,prepareIfcSourceJournal,resumeIfcSourceJournal} from "./ifc-source-stage-journal.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";

const failed="20270101T090708219Z-95042-k1fb36";
const source={root:resolve("."),journal:resolve(import.meta.dirname,"🗑️generated/r400-publish/source"),
 pin:"a638f44e7f65535269657c76745956f300d68a321edae79e2f07e76aa41079aa",
 receipt:"0ad69862324e79a25353246519087b8973ce436a312fa3ed4d6dbc52533c8a1d"};
const prior="58d4d74845a832a8263f3fb1a973ddd52cc7f36166e0604d6d44d41bd264dae2";
const checkout=resolve("../ifc.semio-tech.com");
const fence=async()=>{
 const run=await Bun.file(resolve(".cache/f/runs",failed,"run.json")).json();
 assert.equal(run.id,failed);
 assert.equal(run.state,"failed");
 assert.equal(run.exitCode,1);
 await readPinnedStandaloneIfcSite(checkout,prior);
};

await fence();
const rows=(await inspectIfcSourceJournal(source)).filter(row=>row.live===row.entry.after);
assert.ok(rows.length>0&&rows.every(row=>row.prior));
const files=rows.map(({entry,prior:before})=>({file:entry.file,before:entry.after,after:entry.before!,bytes:before!.length}));
const plan={version:1,scope:"ifc-standalone-r400-fenced-source-restore",files};
const pin=createHash("sha256").update(JSON.stringify(plan,null,2)+"\n").digest("hex");
const recovery=await prepareIfcSourceJournal({root:source.root,journal:resolve(import.meta.dirname,"🗑️generated/r400-fenced-restore"),
 plan,pin,readNext:file=>rows.find(row=>row.entry.file===file)!.prior!.toString("utf8")});
const result=await resumeIfcSourceJournal(recovery,fence);
assert.ok((await inspectIfcSourceJournal(source)).every(row=>row.live===row.entry.before));
await fence();
console.log(JSON.stringify({restored:result,sourceReceipt:recovery.receipt,unchangedPhysicalPackage:prior}));

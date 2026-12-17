import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync,mkdirSync,writeFileSync,rmSync} from "node:fs";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {readCargoTargetPeakV1} from "./🗑️generated/cargo-target-evidence/target.ts";
const here=dirname(fileURLToPath(import.meta.url)),stage=join(here,"🗑️generated/cargo-target-evidence-rust"),root=join(stage,"corpus");
const cases=JSON.parse(readFileSync(join(stage,"cases.json"),"utf8")).cases;
rmSync(root,{recursive:true,force:true});
for(const row of cases){
 assert.equal(JSON.stringify(row.key),row.canonical,row.name);
 assert.equal(createHash("sha256").update(row.canonical,"utf8").digest("hex"),row.hash,row.name);
 const directory=join(root,row.name,"cargo-target-peaks-v1",row.hash);mkdirSync(directory,{recursive:true});
 for(const entry of row.entries)writeFileSync(join(directory,entry.name),entry.content);
 assert.equal(readCargoTargetPeakV1(join(root,row.name),row.key)??null,row.expected,row.name);
}
rmSync(root,{recursive:true,force:true});
console.log("Shared target-peak corpus passed portable reader and independent SHA-256");

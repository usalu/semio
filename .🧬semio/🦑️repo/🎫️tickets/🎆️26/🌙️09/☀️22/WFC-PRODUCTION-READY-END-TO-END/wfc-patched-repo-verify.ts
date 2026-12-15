import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile, copyFile, rename, rm, chmod, mkdir } from "node:fs/promises";
import { basename, join, resolve } from "node:path";
import { decodeCargoProvenanceV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🧾️receipt/🟦️.ts";
const root=resolve(import.meta.dir,"../../../../../../.."),generated=join(import.meta.dir,"🗑️generated");
const captureName=process.argv[2]??"wfc-patched-repo-native-current.json";
assert.match(captureName,/^wfc-patched-repo-native(?:-current)?\.json$/u);
const capturePath=join(generated,captureName),capture=JSON.parse(await readFile(capturePath,"utf8"));
assert.equal(capture.schema,"semio.cargo.capture/v1");assert.deepEqual(capture.exit,{capacity:"none",signal:null,status:0});
assert.ok(capture.command.includes("--profile") && capture.command[capture.command.indexOf("--profile")+1]==="release");
assert.ok(capture.command.includes("semio-framework-repo-cli") && capture.command.includes("repo"));
assert.ok(capture.receipt&&capture.receipt.path===capturePath+".receipt.json");
const hash=(data:Uint8Array)=>createHash("sha256").update(data).digest("hex");
const receiptBytes=await readFile(capture.receipt.path);assert.equal(hash(receiptBytes),capture.receipt.sha256);
const receipt=decodeCargoProvenanceV1(receiptBytes.toString("utf8"));assert.equal(receipt.status,0);assert.equal(receipt.cancelled,false);
const units=receipt.units.filter(u=>u.message.target?.name==="repo"&&u.message.target?.kind?.includes("bin")&&!u.message.profile?.test);
assert.equal(units.length,1,"one real repo binary unit required");
const candidates=units[0]!.artifacts.filter(a=>basename(a.path)===(process.platform==="win32"?"repo.exe":"repo")&&a.sha256);
assert.equal(candidates.length,1,"one recorded executable required");const artifact=candidates[0]!;
const required=[
 "🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🚪️selection/policy.rs",
 "🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🛤️light-lane/🦀️.rs",
 "🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📜️receipt/🦀️.rs",
];
const referenced=receipt.units.flatMap(unit=>unit.inputs);
const witnesses=[];
for(const name of required){
 const path=join(root,name), rows=referenced.filter(row=>resolve(row.path)===path);
 assert.ok(rows.length>0,"compiled source witness missing: "+name);
 const digest=hash(await readFile(path));assert.ok(rows.every(row=>row.kind==="file"&&row.sha256===digest),"source changed: "+name);
 witnesses.push({path,sha256:digest});
}
const source=artifact.stagedPath??artifact.path;assert.equal(hash(await readFile(source)),artifact.sha256,"native executable receipt");
const binaryDirectory=join(generated,"wfc-patched-tool");
await mkdir(binaryDirectory,{recursive:true});
const destination=join(binaryDirectory,process.platform==="win32"?"repo.exe":"repo"),temporary=destination+"."+process.pid+".tmp";
try{await copyFile(source,temporary);await chmod(temporary,0o755);assert.equal(hash(await readFile(temporary)),artifact.sha256);await rename(temporary,destination);}finally{await rm(temporary,{force:true});}
assert.equal(hash(await readFile(capture.receipt.path)),capture.receipt.sha256);assert.equal(hash(await readFile(destination)),artifact.sha256);
for(const witness of witnesses)assert.equal(hash(await readFile(witness.path)),witness.sha256,"source changed during verification");
const proof={schema:"semio.wfc.repo-proof/v1",executable:destination,sha256:artifact.sha256,capture:capturePath,receipt:capture.receipt.path,receiptSha256:capture.receipt.sha256,witnesses};
await Bun.write(join(generated,"wfc-patched-repo-proof.json"),JSON.stringify(proof,null,2)+"\n");console.log(JSON.stringify(proof));

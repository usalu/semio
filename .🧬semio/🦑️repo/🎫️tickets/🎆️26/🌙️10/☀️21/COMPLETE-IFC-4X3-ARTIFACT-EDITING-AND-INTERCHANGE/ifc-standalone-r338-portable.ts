/** 📦 Composes the owned IFC2X3 wall-depth browser workflow. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {existsSync,readFileSync} from "node:fs";
import {dirname,join,relative,resolve} from "node:path";
import {applyWallDepthApp,applyWallDepthDraftReplay} from "./ifc2x3-wall-depth-app-overlay.ts";
import {wallWorkerUpdates} from "./ifc2x3-wall-depth-worker-overlay.ts";
import {wallDepthOwnerPath} from "./ifc2x3-wall-depth-owner-overlay.ts";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const directory=join(root,"🧪️prototype");
const app=join(directory,"app.ts"),draft=join(directory,"draft-replay.ts");
const ownerDirectory=dirname(wallDepthOwnerPath),proof=resolve(ownerDirectory,"wall-depth-proof.ts");
const artifact=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc");
const fixtureRoot=dirname(ownerDirectory);
const token=resolve(import.meta.dirname,"ifc2x3-wall-depth-proof.ts");
const sha=(text:string|Buffer)=>createHash("sha256").update(text).digest("hex");
const replace=(s:string,a:string,b:string)=>{
  assert.equal(s.split(a).length,2,"wall release proof anchor");
  return s.replace(a,()=>b);
};

const guard=new Map([
  ["ifc2x3-wall-depth-worker-overlay.ts","af8e2aa77c572001a2d4d7953033b6b8805f4bcb7c1a3929a663a063fef8a2ac"],
  ["ifc2x3-wall-depth-owner-overlay.ts","823229ed2faba67fea4130acc62e31f7d2cd85fab1e9bef6cf4386d123ae6fde"],
  ["ifc2x3-wall-depth-proof.ts","8a94a257b5234a41776698448a0baac64cc22dbb5c61328bf1e1b91b9d7ae4f9"],
  ["ifc2x3-wall-depth-app-overlay.ts","653cd518dd55a4559d24456cfc590c04064175623151e242c148dfb250bd3373"],
]);
for(const [file,pin] of guard)assert.equal(sha(readFileSync(new URL("./"+file,import.meta.url))),pin,file);

export const updates=wallWorkerUpdates();
const owner=updates.get(wallDepthOwnerPath),candidate=updates.get(token);
assert.ok(owner&&candidate);
updates.delete(token);
updates.set(wallDepthOwnerPath,replace(owner,JSON.stringify(relative(ownerDirectory,token)),JSON.stringify("./wall-depth-proof.ts")));
const graph=resolve(fixtureRoot,"../🧬️schema/📐️geometry/📖️reader/🟦️.ts"),geometry=resolve(artifact,"📐️geometry/🟦️.ts");
updates.set(proof,replace(replace(candidate,JSON.stringify(graph),JSON.stringify(relative(ownerDirectory,graph))),JSON.stringify(geometry),JSON.stringify(relative(ownerDirectory,geometry))));
updates.set(app,applyWallDepthApp(readFileSync(app,"utf8")));
updates.set(draft,applyWallDepthDraftReplay(readFileSync(draft,"utf8")));

export const plan=[...updates].map(([file,text])=>({file:relative(process.cwd(),file),before:existsSync(file)?sha(readFileSync(file)):null,after:sha(text),bytes:Buffer.byteLength(text)}));
if(import.meta.main)await standaloneReleaseCommand({
  app,html:join(directory,"index.html"),build:join(directory,"build.ts"),
  scope:"ifc-standalone-ifc2x3-wall-extrusion-depth",updates,plan,planFile:"ifc-standalone-r338-plan.json",
});

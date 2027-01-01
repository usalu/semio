/** 📦 Composes the guarded quarter-turn texture proof over exact R371b. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {dirname,resolve} from "node:path";
import {appPath} from "./ifc-keyboard-snapshot-overlay";
import {previewUpdates} from "./ifc-standalone-r371-portable";
import {pnSourcePath} from "./ifc-texture-pn-overlay";
import {quarterTurnSourcePath,quarterTurnTextureUpdates} from "./ifc-texture-quarter-turn-overlay";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command";
const hash=(text:string)=>createHash("sha256").update(text).digest("hex"),base=previewUpdates.get(quarterTurnSourcePath),next=quarterTurnTextureUpdates.get(quarterTurnSourcePath);
assert.ok(base&&next);assert.equal(hash(base),"46207b1072203606e89483c5ee37be8dc64f97726fb5a39f9c0e2e8923abfe4a");assert.notEqual(hash(base),hash(next));
assert.equal(hash(previewUpdates.get(pnSourcePath)!),"e1916050135fb9b086eb7ee82885e541e8bf22f325b6db7ac28edc94bd4ec912");
export const updates=new Map(previewUpdates);updates.set(quarterTurnSourcePath,next);
const root=dirname(appPath);
if(import.meta.main)await standaloneReleaseCommand({app:appPath,html:resolve(root,"index.html"),build:resolve(root,"build.ts"),scope:"ifc-standalone-quarter-turn-textures",updates,plan:[],planFile:"ifc-standalone-r372-plan.json"});

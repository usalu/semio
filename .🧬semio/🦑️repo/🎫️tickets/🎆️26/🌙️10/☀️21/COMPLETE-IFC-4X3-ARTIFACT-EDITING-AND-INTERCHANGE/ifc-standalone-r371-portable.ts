/** 📦 Composes the bounded PnIndex texture decoder over the signed repeat candidate. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {appPath} from "./ifc-keyboard-snapshot-overlay.ts";
import {candidateUpdates} from "./ifc-standalone-r370-portable.ts";
import {pnSourcePath,pnTextureSource} from "./ifc-texture-pn-overlay.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const directory=dirname(appPath);
const original=readFileSync(pnSourcePath);
assert.equal(createHash("sha256").update(original).digest("hex"),"6b957ae487ac1290820e9196de4cc314bd12aa984762b03809db3bbd42f025cb");
assert.ok(!candidateUpdates.has(pnSourcePath));
export const previewUpdates=new Map(candidateUpdates);
previewUpdates.set(pnSourcePath,pnTextureSource());
if(import.meta.main){
 assert.notEqual(process.argv[2],"--plan","R371 is a preview-only candidate");
 await standaloneReleaseCommand({
  app:appPath,html:resolve(directory,"index.html"),build:resolve(directory,"build.ts"),
  scope:"ifc-standalone-indexed-texture-corners",updates:previewUpdates,plan:[],planFile:"ifc-standalone-r371-plan.json",
 });
}

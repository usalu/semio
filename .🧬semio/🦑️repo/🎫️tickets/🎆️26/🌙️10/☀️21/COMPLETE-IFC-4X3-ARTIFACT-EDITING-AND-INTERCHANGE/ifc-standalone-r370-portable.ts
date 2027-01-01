/** 📦 Builds the signed UV candidate against authenticated R369 source. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { lstatSync,readFileSync } from "node:fs";
import { dirname,relative,resolve } from "node:path";
import { appPath } from "./ifc-keyboard-snapshot-overlay.ts";
import { captureR370Predecessor } from "./ifc-r370-source-cut.ts";
import { signedTexturePreviewUpdates } from "./ifc-texture-signed-overlay.ts";
import { standaloneReleaseCommand } from "./ifc-standalone-release-command.ts";

const directory=dirname(appPath),texture=resolve(directory,"texture.ts");
const live=captureR370Predecessor(path=>{
 const stat=lstatSync(path,{throwIfNoEntry:false});
 if(!stat)return undefined;
 assert.ok(stat.isFile()&&!stat.isSymbolicLink(),path);
 return readFileSync(path,"utf8");
});
const baseline=live??(await import("./ifc-standalone-r369-portable.ts")).updates;
export const candidateUpdates=signedTexturePreviewUpdates(baseline);
const postimage=candidateUpdates.get(texture)!;
export const updates=new Map([[texture,postimage]]);
const digest=(text:string)=>createHash("sha256").update(text).digest("hex");
export const plan=live?[{
 file:relative(process.cwd(),texture),before:digest(live.get(texture)!),after:digest(postimage),bytes:Buffer.byteLength(postimage),
}]:[];

if(import.meta.main){
 if(process.argv[2]==="--plan")assert.ok(live,"Install source plan requires complete authentic R369 ordinary source");
 await standaloneReleaseCommand({
  app:appPath,html:resolve(directory,"index.html"),build:resolve(directory,"build.ts"),
  scope:"ifc-standalone-signed-texture-repeat",updates:candidateUpdates,plan,planFile:"ifc-standalone-r370-plan.json",
 });
}

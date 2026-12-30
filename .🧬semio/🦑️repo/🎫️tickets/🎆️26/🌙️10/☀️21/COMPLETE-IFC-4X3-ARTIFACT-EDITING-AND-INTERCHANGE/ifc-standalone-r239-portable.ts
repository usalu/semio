/** 🎞️ Stages localized recovery for interrupted preview rendering. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,join,relative} from "node:path";
import {files,preimages,updates as previewErrorUpdates} from "./ifc-frame-error-overlay.ts";

export const {app,index:html}=files;
export const build=join(dirname(app),"build.ts");
export const scope="ifc-standalone-preview-frame-recovery";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
assert.equal(hash(readFileSync(join(import.meta.dirname,"ifc-frame-error-overlay.ts"))),"3ed1fcbc9c3469461fd6393a33b91a2879d5383ad3f0f6b04d02f178bc04f39b");
const postimages=new Map([
  [app,"c3fc06976b20a695d4a14edc6326b818a940108335928c3df9f80f7a1a5862b5"],
  [html,"3b52df4a7703bdc334e974adf4e50c30eaa2bc0221db6efad483d351077f78fb"],
]);
export const updates=previewErrorUpdates();
assert.equal(updates.size,postimages.size);
export const plan=[...updates].map(([path,updated])=>{
  const before=preimages.get(path),after=hash(updated);
  assert.ok(before);
  assert.equal(after,postimages.get(path));
  return {file:relative(process.cwd(),path).split("\\").join("/"),before,after,bytes:Buffer.byteLength(updated)};
});

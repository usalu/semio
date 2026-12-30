/** 🧩 Composes bounded numeric authoring and the directly placed IFC composite profile. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { dirname, join, relative } from "node:path";
import { app, numericAuthorUpdates } from "./ifc-numeric-author-paste-overlay.ts";
import { geometry, geometrySource, polylineSource, pins } from "./ifc-composite-semicircle-overlay.ts";

const prototype = dirname(app);
export {app};
export const html = join(prototype,"index.html"), build = join(prototype,"build.ts");
export const scope = "ifc-standalone-composite-profile-and-author-paste";
export const hash = (value:string|Buffer) => createHash("sha256").update(value).digest("hex");
export const updates = numericAuthorUpdates();
if(process.env.IFC_R212_PASTE_ONLY!=="1"){
  for(const [path,pin] of pins){
    const source=readFileSync(path,"utf8");
    assert.equal(hash(source),pin);
    assert.ok(!updates.has(path));
    updates.set(path,(path===geometry?geometrySource:polylineSource)(source));
  }
}
export const plan=[...updates].map(([path,body])=>({
  file:relative(process.cwd(),path).split("\\").join("/"),
  before:hash(readFileSync(path)),after:hash(body),bytes:Buffer.byteLength(body),
}));

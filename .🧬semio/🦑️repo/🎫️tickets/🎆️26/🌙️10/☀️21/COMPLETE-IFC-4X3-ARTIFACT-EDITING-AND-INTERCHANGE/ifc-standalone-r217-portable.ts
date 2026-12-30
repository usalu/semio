/** 🖥️ Stages a desktop inspector preference and a diagnosed bounded IFC preview recovery. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { dirname, join, relative } from "node:path";
import { app,html,inspectorWidthUpdates } from "./ifc-inspector-width-overlay.ts";
import { geometry,polyline,geometrySource,polylineSource,appSource,pins } from "./ifc-ellipse-recovery-overlay.ts";

export {app,html};
export const build=join(dirname(app),"build.ts"),scope="ifc-standalone-inspector-width-and-ellipse-recovery";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
export const updates=inspectorWidthUpdates();
if(process.env.IFC_R217_WIDTH_ONLY!=="1"){
  for(const [path,transform] of [[geometry,geometrySource],[polyline,polylineSource],[app,appSource]] as const){
    const source=readFileSync(path,"utf8");
    assert.equal(hash(source),pins.get(path));
    updates.set(path,transform(updates.get(path)??source));
  }
}
export const plan=[...updates].map(([path,body])=>({
  file:relative(process.cwd(),path).split("\\").join("/"),
  before:hash(readFileSync(path)),after:hash(body),bytes:Buffer.byteLength(body),
}));

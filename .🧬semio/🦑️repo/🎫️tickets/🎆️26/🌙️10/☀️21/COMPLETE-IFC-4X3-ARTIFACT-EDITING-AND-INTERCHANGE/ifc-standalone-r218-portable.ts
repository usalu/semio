/** ⚙️ Stages private property transitions and truthful geometry preparation progress. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { dirname, join, relative } from "node:path";
import { app,appPin,applyGeometryProgress } from "./ifc-geometry-progress-overlay.ts";
import { axislessUnsetUpdates } from "./ifc-unset-app-overlay.ts";

const prototype=dirname(app);
export {app};
export const html=join(prototype,"index.html"),build=join(prototype,"build.ts");
export const scope="ifc-standalone-geometry-progress-and-property-unset";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
assert.equal(hash(readFileSync(app)),appPin);
export const updates=axislessUnsetUpdates();
const application=updates.get(app);
assert.ok(application);
updates.set(app,applyGeometryProgress(application));
export const plan=[...updates].map(([path,body])=>({
  file:relative(process.cwd(),path).split("\\").join("/"),
  before:hash(readFileSync(path)),after:hash(body),bytes:Buffer.byteLength(body),
}));

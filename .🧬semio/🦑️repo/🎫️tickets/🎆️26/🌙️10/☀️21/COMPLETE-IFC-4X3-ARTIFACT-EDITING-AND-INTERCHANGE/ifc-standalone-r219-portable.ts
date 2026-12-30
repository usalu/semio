/** 🔭 Stages authored Cartesian preview placement and nominal-value source fencing. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,join,relative} from "node:path";
import {app,appSource,geometry,geometrySource,pins} from "./ifc-linear-fallback-overlay.ts";
import {appUpdate} from "./ifc-unset-identity-overlay.ts";

const prototype=dirname(app);
export {app};
export const html=join(prototype,"index.html"),build=join(prototype,"build.ts");
export const scope="ifc-standalone-linear-placement-and-source-fence";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
const geometryBefore=readFileSync(geometry,"utf8");
assert.equal(hash(geometryBefore),pins.get(geometry));
const geometryAfter=geometrySource(geometryBefore);
assert.equal(hash(geometryAfter),"d9bdc6cb15e04c88780aa573911b5112515823fc26b5ca650c6ee9ca460fdc0e");
export const updates=new Map([[geometry,geometryAfter],[app,appSource(appUpdate())]]);
export const plan=[...updates].map(([path,body])=>({
  file:relative(process.cwd(),path).split("\\").join("/"),
  before:hash(readFileSync(path)),after:hash(body),bytes:Buffer.byteLength(body),
}));

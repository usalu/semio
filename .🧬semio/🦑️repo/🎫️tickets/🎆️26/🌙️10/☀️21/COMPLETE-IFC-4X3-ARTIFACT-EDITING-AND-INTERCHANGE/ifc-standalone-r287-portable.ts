/** 🎛️ Composes mapped straight section previews and native temperature inspection. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative,resolve} from "node:path";
import {sectionedTypeSource,typePreview} from "./ifc-straight-sectioned-type-overlay.ts";
import {temperatureRelease} from "./ifc4-temperature-release.ts";

const directory=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(directory,"app.ts"),html=join(directory,"index.html"),build=join(directory,"build.ts");
export const scope="ifc-standalone-sectioned-type-and-temperature";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
assert.equal(hash(readFileSync(join(import.meta.dirname,"ifc4-temperature-release-plan.json"))),"155b04c9c70187a611d85177eb187e583917d62550cbe280c47fd3ebea21c466");
const release=temperatureRelease();
assert.equal(release.removals.size,0);
export const updates=new Map<string,string>([[typePreview,sectionedTypeSource(readFileSync(typePreview,"utf8"))]]);
for(const [file,source] of release.updates){
  const path=resolve(file);
  assert.ok(!updates.has(path),"Unexpected overlapping release file "+file);
  updates.set(path,source);
}
export const plan=[...updates].map(([file,result])=>({file:relative(process.cwd(),file).replaceAll(String.fromCharCode(92),"/"),before:hash(readFileSync(file)),after:hash(result),bytes:Buffer.byteLength(result)}));

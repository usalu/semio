import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {basename,join,relative,resolve} from "node:path";
import {ifc4IdentifierUpdates} from "./ifc4-private-identifier-overlay.ts";
import {source as rotationNoop} from "./ifc-rotation-noop-overlay.ts";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(root,"app.ts"),html=join(root,"index.html"),build=join(root,"build.ts");
export const scope="ifc-standalone-ifc4-private-identifier";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
assert.equal(hash(readFileSync(join(import.meta.dirname,"ifc4-private-identifier-overlay.ts"))),"7dad45ca4e52380fa0dc773ad55a2ce090deb1003619aa77567959ad3a143fd4");
assert.equal(hash(readFileSync(app)),"0dcc07b34a83923b1cc16d04f8da80dc3f29a41fee00da9930d94a5f5bf8ab87");
export const updates=ifc4IdentifierUpdates();
const pins=new Map([
 ["private_label.ts","79f2472ccaaee2481b288ad2e686a92f807ebff49091aed3305d369dba63ccff"],
 ["name-owner.ts","d84fe7523267f76f4c8349fa9b6a336da9e94e08a2888f607933dc3bcf123e25"]
]);
assert.equal(updates.size,pins.size);
for(const [path,value] of updates)assert.equal(hash(value),pins.get(basename(path)));
assert.equal(hash(readFileSync(join(import.meta.dirname,"ifc-rotation-noop-overlay.ts"))),"c1c25b8c669b7f9650f947ab8ca76fff3b73c2f08d44a939aa9ae5fd0877bde6");
const rotated=rotationNoop(readFileSync(app,"utf8"));
assert.equal(hash(rotated),"289e6cbd3e5c2d11e07008598ed1e2dd0cb3447c8a7d550501e841de80192278");
assert.ok(!updates.has(app));
updates.set(app,rotated);
export const plan=[...updates].map(([path,updated])=>({file:relative(process.cwd(),path).replaceAll("\\","/"),before:hash(readFileSync(path)),after:hash(updated),bytes:Buffer.byteLength(updated)}));

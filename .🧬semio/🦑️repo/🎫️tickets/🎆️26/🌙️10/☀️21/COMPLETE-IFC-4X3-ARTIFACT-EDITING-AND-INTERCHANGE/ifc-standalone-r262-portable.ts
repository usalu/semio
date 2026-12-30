import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {basename,join,relative,resolve} from "node:path";
import {filterAxisCarriers} from "./ifc-axis-carrier-filter-overlay.ts";
import {source as fillingNoop} from "./ifc-filling-noop-overlay.ts";
import {labelNoopUpdates} from "./ifc4-label-noop-r261-overlay.ts";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(root,"app.ts"),html=join(root,"index.html"),build=join(root,"build.ts");
export const scope="ifc-standalone-noop-and-axis-carriers";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
for(const [file,pin] of [
 ["ifc-axis-carrier-filter-overlay.ts","41cce1d069c74c18f2ad6e6414453dd5c16a748f290dc23c1794ca28a6a12089"],
 ["ifc4-label-noop-r261-overlay.ts","620be15ef4bf468bfb6c9456cadf0f3fdfc0bba0bf4648bb9f5cb3800a1a4bd5"],
 ["ifc-filling-noop-overlay.ts","161734514552fffdf483995a4a9cb805bd515e1040563437dc0264b3c8ce7f51"]
] as const)assert.equal(hash(readFileSync(join(import.meta.dirname,file))),pin);
const original=readFileSync(app,"utf8"),axis=join(root,"axis-preview.ts"),axisOriginal=readFileSync(axis,"utf8");
assert.equal(hash(original),"12deb83411ca7c8b9a09a0c32ae5b0e5227c87cd556c193412b875ac2a748b68");
assert.equal(hash(axisOriginal),"d5a326a9e9d1c98803dfd6907993961d1fefdd76aa95e76cfa1aee9a4d94bf04");
const filling=fillingNoop(original),axisNext=filterAxisCarriers(axisOriginal);
assert.equal(hash(filling),"745ac696c55c1280cdae78e35fcc6a4f76d5221cb2d64a2f5eeeeed7523187c1");
assert.equal(hash(axisNext),"f116511c323ba7dc8e8c5b3fefa038403d0ebbf9c32f52afe735f02fe563b786");
const labelUpdates=labelNoopUpdates();
const pins=new Map([
 ["name-owner.ts","963ff02e49d10729bf20406815d32dd71c0fc77e9b609b5bbbc2102dd63efc27"],
 ["edition.ts","8e401039da1af08aa2e6911870cc010eec0a7fe4a78b5db1089e56903d89c889"],
 ["edition-worker.ts","e8f547cf3ad1f6bee20c2fac4f317b3125678df3b042caf34aa71f558005cfea"],
 ["app.ts","dcb4773a6fe65072d70eb206c00810bd63c564b3f1716a349d417ec1240862f5"],
 ["earlier-property-panel.ts","580d489d781f701a42a17dd060f8571e90b0d64ff9a01eafca22bbf0e411122b"]
]);
assert.equal(labelUpdates.size,pins.size);
for(const [path,value] of labelUpdates)assert.equal(hash(value),pins.get(basename(path)));
const labelled=labelUpdates.get(app)!;
const old="result=applied;showEditionEdit(current,applied,edit);",next="result=applied;if(!applied.unchanged)showEditionEdit(current,applied,edit);";
assert.equal(original.split(old).length,2);
assert.equal(labelled,original.replace(old,next));
assert.equal(filling.split(old).length,2);
const combined=fillingNoop(labelled);
assert.equal(combined,filling.replace(old,next));
export const updates=labelUpdates;
updates.set(app,combined);
updates.set(axis,axisNext);
export const plan=[...updates].map(([path,updated])=>({file:relative(process.cwd(),path).replaceAll("\\","/"),before:hash(readFileSync(path)),after:hash(updated),bytes:Buffer.byteLength(updated)}));

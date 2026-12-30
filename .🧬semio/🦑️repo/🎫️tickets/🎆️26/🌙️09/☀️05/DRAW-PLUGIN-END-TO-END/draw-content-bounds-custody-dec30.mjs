/** 🧪️ Shows actual canvas record custody without changing the product process. */
import assert from "node:assert/strict";
import { pathToFileURL } from "node:url";
import { resolve } from "node:path";
const path = "🧰️framework/🔨️modules/🖱️ui/🎬️scene/🛤️lanes/🧩️records/🟦️.ts";
const {canvas2dLayerRecords,canvas2dFoldedLayersJson,canvas2dManifestPicture}=await import(pathToFileURL(resolve(path)));
const base=JSON.stringify([{id:"sample",segments:[{kind:"move",to:[1,2]},{kind:"line",to:[3,4]}]}]);
const first=canvas2dLayerRecords(base), second=canvas2dLayerRecords(base);
assert.strictEqual(first[0].segments,second[0].segments);
const folded=canvas2dFoldedLayersJson(base,JSON.stringify([{id:"overlay",role:"meta"}]));
assert.strictEqual(first[0].segments,canvas2dLayerRecords(folded)[0].segments);
const supplied=[{id:"manifest",segments:[{kind:"move",to:[5,6]}]}];
const entries=[{id:"chunk:sample",content:"sample-hash",records:1}];
const picture=canvas2dManifestPicture(entries,new Map([["sample-hash",supplied]]),new Map());
assert.strictEqual(canvas2dLayerRecords(picture.layersJson)[0].segments,supplied[0].segments);
supplied[0].segments[0].to[0]=99;
assert.equal(canvas2dLayerRecords(picture.layersJson)[0].segments[0].to[0],99);
console.log("Parsed/folded and supplied-manifest segment identities are shared; caller-provided arrays are not frozen.");

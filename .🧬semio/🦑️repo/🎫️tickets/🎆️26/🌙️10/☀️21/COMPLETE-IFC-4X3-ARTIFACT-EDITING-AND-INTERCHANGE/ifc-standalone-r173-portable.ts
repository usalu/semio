import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,relative,resolve,sep} from "node:path";
import {sourceFile as typePreview,preimage as typeBefore,facetedTypeSource} from "./ifc-faceted-type-overlay.ts";

const sha=(body:string)=>createHash("sha256").update(body).digest("hex");
export const prototype=resolve(dirname(typePreview),"../🧪️prototype");
const app=resolve(prototype,"app.ts"),appBefore=readFileSync(app,"utf8"),typeSource=readFileSync(typePreview,"utf8");
assert.equal(sha(appBefore),"39e0c32340f3914cfc7cda6a7fa45597e390d852f654987170ba28447aa37497");
assert.equal(sha(typeSource),typeBefore);
let appAfter=appBefore;
for(const [a,b] of [
  ['typeLimit: "Materials, textures and closed-solid verification are omitted"','typeLimit: "Geometry only"'],
  ['typeLimit: "Materialien, Texturen und die Prüfung auf geschlossene Volumenkörper fehlen"','typeLimit: "Nur Geometrie"'],
] as const){
  assert.equal(appAfter.split(a).length,2,"type summary anchor");
  appAfter=appAfter.replace(a,b);
}
export const updates=new Map([[typePreview,facetedTypeSource(typeSource)],[app,appAfter]]);
export const plan=[...updates].map(([file,next])=>({file:relative(process.cwd(),file).split(sep).join("/"),before:sha(readFileSync(file,"utf8")),after:sha(next),bytes:Buffer.byteLength(next)}));
if(import.meta.main)console.log(JSON.stringify({version:1,scope:"ifc-standalone-faceted-types",files:plan},null,2));

/** 🔁 Verifies the pinned Pages handoff preserves old IFC2X3 and new millimetre IFC4 drafts. */
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {dirname, resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {plugin} from "bun";
import {buildRailMmFixture} from "./ifc4-rail-mm-fixture.ts";

const script=resolve(import.meta.dirname,"ifc-r339-release-handoff.ts");
const fixture=await buildRailMmFixture();
let source=readFileSync(script,"utf8");
const once=(from:string,to:string)=>{
  assert.equal(source.split(from).length,2,from);
  source=source.replace(from,()=>to);
};
const start=source.indexOf('  const original=await readFile(');
const end=source.indexOf('  await page.locator("#file").setInputFiles({name,',start);
assert.ok(start>0&&end>start);
source=source.slice(0,start)+
  "  const original=${"+JSON.stringify(JSON.stringify(fixture.before))+"};\n"+
  "  const edited=${"+JSON.stringify(JSON.stringify(fixture.after))+"};\n"+source.slice(end);
once('const name="rail-wall-offline.ifc";','const name="rail-wall-offline-mm.ifc";');
once('await editWallDepth(page,219,"2.8 m","3.5","m");','await editWallDepth(page,219,"2800. mm","3500","mm");');
once('Extrusion depth: 3.5 m','Extrusion depth: 3500. mm');
once('oldWall:true,railVerified,wallVerified','oldWall:true,railVerified,millimetres:true,wallVerified');
plugin({name:"millimetres-release-handoff",setup(builder){
  builder.onLoad({filter:/ifc-r339-release-handoff[.]ts$/u},()=>({contents:source,loader:"ts",resolveDir:dirname(script)}));
}});
await import(pathToFileURL(script).href);

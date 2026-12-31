/** 🔁 Verifies an exact native column quantity draft after a release update and origin outage. */
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {plugin} from "bun";
import {columnQtoFixture} from "./ifc4-column-qto-fixture.ts";

const script=resolve(import.meta.dirname,"ifc-r339-release-handoff.ts");
const {before,after}=columnQtoFixture("metres");
let source=readFileSync(script,"utf8");
const once=(from:string,to:string)=>{
  assert.equal(source.split(from).length,2,from);
  source=source.replace(from,()=>to);
};
const start=source.indexOf('  const original=await readFile(');
const end=source.indexOf('  await page.locator("#file").setInputFiles({name,',start);
assert.ok(start>0&&end>start);
source=source.slice(0,start)+
  "  const original=${"+JSON.stringify(JSON.stringify(before))+"};\n"+
  "  const edited=${"+JSON.stringify(JSON.stringify(after))+"};\n"+source.slice(end);
once('const name="rail-wall-offline.ifc";','const name="column-qto-offline.ifc";');
once('await editWallDepth(page,219,"2.8 m","3.5","m");','await editWallDepth(page,512,"3. m","4.","m");');
once('value="219"','value="512"');
once('inputValue()!=="219"','inputValue()!=="512"');
once('.fill("#219")','.fill("#512")');
once('.selectOption("219")','.selectOption("512")');
once('Extrusion depth: 3.5 m','Extrusion depth: 4. m');
once('Selected IFC4 wall fitted raster','Selected IFC4 column fitted raster');
once('oldWall:true,railVerified,wallVerified','oldWall:true,columnQuantities:railVerified,wallVerified');
plugin({name:"column-qto-release-handoff",setup(builder){
  builder.onLoad({filter:/ifc-r339-release-handoff[.]ts$/u},()=>({contents:source,loader:"ts",resolveDir:dirname(script)}));
}});
await import(pathToFileURL(script).href);

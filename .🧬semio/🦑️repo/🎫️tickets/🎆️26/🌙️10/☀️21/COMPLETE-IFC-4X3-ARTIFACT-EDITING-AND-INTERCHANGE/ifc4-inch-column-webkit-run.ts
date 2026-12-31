/** 🍎 Runs the authenticated native inch column and history through system WebKit. */
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {dirname, resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {plugin} from "bun";

const runner=resolve(import.meta.dirname,"ifc-r342-webkit-mm-run.ts");
let source=readFileSync(runner,"utf8");
const once=(from:string,to:string)=>{
  assert.equal(source.split(from).length,2,from);
  source=source.replace(from,()=>to);
};
once('import {buildRailMmFixture} from "./ifc4-rail-mm-fixture.ts";','import {inchColumnFixture} from "./ifc4-inch-column-fixture.ts";');
once('import {buildRailSiblingFixture} from "./ifc4-rail-large-sibling-fixture.ts";','');
const fixtureStart=source.indexOf('const siblings=process.env.IFC_WEBKIT_RAIL_SIBLINGS');
const fixtureEnd=source.indexOf('await Bun.write(sourceFile,before);',fixtureStart);
assert.ok(fixtureStart>0&&fixtureEnd>fixtureStart);
source=source.slice(0,fixtureStart)+
  'const {before,after}=inchColumnFixture();\nconst sourceFile=resolve(here,"🗑️generated/wk-inch-column-source.ifc");\n'+source.slice(fixtureEnd);
once('const probeName="./🗑️generated/mm-wk-"+variant+(siblings?"-siblings":"")+".js";',
  'const probeName="./🗑️generated/inch-column-wk-"+variant+".js";');
once('replaceAll("270549","219")','replaceAll("270549","512")');
once('rail-wall-mm.ifc','inch-column.ifc');
once('Extrusionstiefe: 2800. mm','Extrusionstiefe: 120. in');
once('select(input,"3500,","input");','select(input,"144,","input");');
const quantityStart=source.indexOf("probe=replace(probe,'    await exact(edited);");
const quantityEnd=source.indexOf("await Bun.write(resolve(here,probeName),probe);",quantityStart);
assert.ok(quantityStart>0&&quantityEnd>quantityStart);
source=source.slice(0,quantityStart)+
  'probe=replace(probe,"Extrusionstiefe (mm)","Extrusionstiefe (in)");\n'+source.slice(quantityEnd);
once('selected:219,nativeDepth:3500,\n      units:["mm","m²","m³"],sourceBytes:original.length,quantityRows:8,',
  'selected:512,nativeDepth:144,unit:"in",sourceBytes:original.length,');
plugin({name:"inch-column-webkit",setup(builder){
  builder.onLoad({filter:/ifc-r342-webkit-mm-run[.]ts$/u},()=>({contents:source,loader:"ts",resolveDir:dirname(runner)}));
}});
await import(pathToFileURL(runner).href);

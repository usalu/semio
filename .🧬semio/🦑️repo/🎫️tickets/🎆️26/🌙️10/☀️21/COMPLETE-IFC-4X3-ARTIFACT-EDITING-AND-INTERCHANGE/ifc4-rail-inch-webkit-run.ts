/** 🍎 Runs the authenticated native inch wall and eight quantity labels in system WebKit. */
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {plugin} from "bun";

const runner=resolve(import.meta.dirname,"ifc-r342-webkit-mm-run.ts");
let source=readFileSync(runner,"utf8");
const once=(from:string,to:string)=>{
  assert.equal(source.split(from).length,2,from);
  source=source.replace(from,()=>to);
};
once('import {buildRailMmFixture} from "./ifc4-rail-mm-fixture.ts";','import {buildRailInchFixture} from "./ifc4-rail-inch-fixture.ts";');
once('import {buildRailSiblingFixture} from "./ifc4-rail-large-sibling-fixture.ts";','');
once('const {before,after}=await (siblings?buildRailSiblingFixture():buildRailMmFixture());','const {before,after}=await buildRailInchFixture();');
once('wk-mm-source-','wk-inch-wall-source-');
once('mm-wk-','inch-wall-wk-');
once('rail-wall-mm.ifc','rail-wall-inch.ifc');
once('Extrusionstiefe: 2800. mm','Extrusionstiefe: 120. in');
once('select(input,"3500,","input");','select(input,"144,","input");');
once('[[625,8000,"mm"],[626,300,"mm"],[627,3500,"mm"],[628,2.4,"m²"],',
  '[[625,96,"in"],[626,12,"in"],[627,144,"in"],[628,0.74322432,"m²"],');
once('[629,28,"m²"],[630,28,"m²"],[631,8.4,"m³"],[632,8.4,"m³"]]',
  '[629,8.91869184,"m²"],[630,8.91869184,"m²"],[631,2.718417272832,"m³"],[632,2.718417272832,"m³"]]');
once('nativeDepth:3500','nativeDepth:144');
once('units:["mm","m²","m³"]','units:["in","m²","m³"]');
once('await Bun.write(resolve(here,probeName),probe);','probe=replace(probe,"Extrusionstiefe (mm)","Extrusionstiefe (in)");\nawait Bun.write(resolve(here,probeName),probe);');
plugin({name:"inch-wall-webkit",setup(builder){
  builder.onLoad({filter:/ifc-r342-webkit-mm-run[.]ts$/u},()=>({contents:source,loader:"ts",resolveDir:dirname(runner)}));
}});
await import(pathToFileURL(runner).href);

/** 🍎 Verifies exact native foot wall edits and quantity labels in system WebKit. */
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {plugin} from "bun";

const runner=resolve(import.meta.dirname,"ifc4-rail-inch-webkit-run.ts");
let source=readFileSync(runner,"utf8");
const once=(from:string,to:string)=>{
  assert.equal(source.split(from).length,2,from);
  source=source.replace(from,()=>to);
};
once('import {buildRailInchFixture} from "./ifc4-rail-inch-fixture.ts";','import {buildRailFootFixture} from "./ifc4-rail-foot-fixture.ts";');
once('await buildRailInchFixture()','await buildRailFootFixture()');
once("wk-inch-wall-source-","wk-foot-wall-source-");
once("inch-wall-wk-","foot-wall-wk-");
once("rail-wall-inch.ifc","rail-wall-foot.ifc");
once("Extrusionstiefe: 120. in","Extrusionstiefe: 10. ft");
once('select(input,"144,","input");','select(input,"12,","input");');
once('[[625,96,"in"],[626,12,"in"],[627,144,"in"],','[[625,8,"ft"],[626,1,"ft"],[627,12,"ft"],');
once("nativeDepth:144","nativeDepth:12");
once('units:["in","m²","m³"]','units:["ft","m²","m³"]');
once("Extrusionstiefe (in)","Extrusionstiefe (ft)");
plugin({name:"foot-wall-webkit",setup(builder){
  builder.onLoad({filter:/ifc4-rail-inch-webkit-run[.]ts$/u},()=>({contents:source,loader:"ts",resolveDir:dirname(runner)}));
}});
await import(pathToFileURL(runner).href);

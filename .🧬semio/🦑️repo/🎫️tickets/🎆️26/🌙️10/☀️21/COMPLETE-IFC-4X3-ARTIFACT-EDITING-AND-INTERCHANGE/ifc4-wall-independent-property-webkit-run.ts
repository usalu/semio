/** 🍎 Verifies existing read-only quantity provenance while leaving a native label editable. */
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
const records=[
  "#1310=IFCPROPERTYSINGLEVALUE('Reference',$,IFCLABEL('Existing'),$);",
  "#1311=IFCPROPERTYSET('0VR9VgJ8P5X9qES$MRi_N4',$,'Pset_WallCommon',$,(#1310));",
  "#1312=IFCRELDEFINESBYPROPERTIES('0VR9VgJ8P5X9qES$MRi_N5',$,$,$,(#219),#1311);",
];
const boundary="\nENDSEC;\nEND-ISO-10303-21;";
const original='const {before,after}=await buildRailInchFixture();';
const replacement="const fixture=await buildRailInchFixture(),before=fixture.before.replace("+
  JSON.stringify(boundary)+","+JSON.stringify("\n"+records.join("\n")+boundary)+"),after=fixture.after.replace("+
  JSON.stringify(boundary)+","+JSON.stringify("\n"+records.join("\n")+boundary)+");";
once(original,replacement.replaceAll("\\","\\\\").replaceAll("'","\\'"));
once("wk-inch-wall-source-","wk-wall-property-source-");
once("inch-wall-wk-","wall-property-wk-");
const after="probe=replace(probe,\\'    if(canvas.toDataURL()===frame)\\',\\'    select(props,\"o:1312:1311:1310\");\\\\n    (await control(\"earlier-property-check\")).click();\\\\n    await wait(()=>!byId(\"property-value\").readOnly);\\\\n    if(byId(\"property-value\").value!==\"Existing\")throw Error(\"Changed independent label\");\\\\n    if(canvas.toDataURL()===frame)\\');\\nawait Bun.write(resolve(here,probeName),probe);";
once('await Bun.write(resolve(here,probeName),probe);\');',after+"');");
plugin({name:"independent-wall-property-webkit",setup(builder){
  builder.onLoad({filter:/ifc4-rail-inch-webkit-run[.]ts$/u},()=>({contents:source,loader:"ts",resolveDir:dirname(runner)}));
}});
await import(pathToFileURL(runner).href);

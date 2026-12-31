/** 🦊 Verifies German native millimetre editing and downloads in stock Firefox. */
import {plugin} from "bun";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {millimetrePsets} from "./ifc-r335-fixture.ts";

const directory=import.meta.dirname,driver=resolve(directory,"ifc-firefox-bidi-smoke.mjs");
const sourcePath=resolve(directory,"🗑️generated/r335-mm.ifc");
await Bun.write(sourcePath,millimetrePsets());
const source=readFileSync(driver,"utf8");
const anchor='  await snapshot();\n  console.log(JSON.stringify({modalHistory';
const extra='  const nativeUnits=await followup("--native-depth-units",async controls=>(await import("./ifc-firefox-ifc4-depth.mjs")).checkDepth(controls,'+JSON.stringify({
  sourcePath,from:"#509=IFCEXTRUDEDAREASOLID(#504,#2,#203,3000.);",to:"#509=IFCEXTRUDEDAREASOLID(#504,#2,#203,4000.5);",entered:"4000,5",unit:"mm",
})+'));\n  console.log(JSON.stringify({nativeUnits}));\n';
if(source.split(anchor).length!==2)throw Error("Firefox driver anchor");
plugin({name:"native-depth-unit-firefox",setup(builder){builder.onLoad({filter:/ifc-firefox-bidi-smoke[.]mjs$/u},()=>({contents:source.replace(anchor,extra+anchor),loader:"js",resolveDir:dirname(driver)}));}});
process.argv.push("--native-depth-units");
await import(pathToFileURL(driver).href);

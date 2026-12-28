// Runs the carried-font laws under Node with type stripping (not the test runner). Run from the repository root.
import {readFileSync} from "node:fs";
import {fileURLToPath,pathToFileURL} from "node:url";
import {resolve} from "node:path";
import {createRequire} from "node:module";
const base="🧰️framework/🔨️modules/◻️2d/📝️text/🔤️font/📇️catalog/🧺️carried";
const load=path=>import(pathToFileURL(resolve(path)).href);
const laws=await load(base+"/🧪️tests/⚖️laws/🟦️.ts"),law=JSON.parse(readFileSync(base+"/🧪️tests/🧫️fixtures/🔣️.json","utf8"));
const framework=pathToFileURL(resolve("🧰️framework")+"/"),read=async url=>new Uint8Array(readFileSync(fileURLToPath(url)));
const opentype=createRequire(resolve("package.json"))("opentype.js");
const glyphOf=(bytes,scalar)=>opentype.parse(bytes.slice().buffer).charToGlyphIndex(scalar);
for(const row of law.families){
  const{built,carried}=await laws.compareCarried(law,row,framework,read);
  console.log(row.family,JSON.stringify(built)===JSON.stringify(carried)?"identical":"DIFFERENT",built.lines.length,"lines",built.glyphs.length,"glyphs",built.segments.length,"segments");
}
for(const row of law.hostile){const ends=await laws.hostileEnds(law,row,framework,read,glyphOf);console.log(row.name,ends,ends===row.ends?"as expected":"UNEXPECTED");}

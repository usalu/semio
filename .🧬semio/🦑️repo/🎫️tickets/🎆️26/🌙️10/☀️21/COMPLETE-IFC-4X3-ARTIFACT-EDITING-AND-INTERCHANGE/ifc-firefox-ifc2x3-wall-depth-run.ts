/** 🧰 Attaches IFC2X3 wall proof to the pinned stock Firefox runner. */
import {plugin} from "bun";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {pathToFileURL} from "node:url";
const file=resolve(import.meta.dirname,"ifc-firefox-bidi-smoke.mjs"),source=readFileSync(file,"utf8");
const anchor='  await snapshot();\n  console.log(JSON.stringify({modalHistory';
const extra='  const wallDepth=await followup("--wall-depth",async controls=>(await import("./ifc-firefox-ifc2x3-wall-depth.mjs")).checkWallDepth(controls));\n  console.log(JSON.stringify({wallDepth}));\n';
const startup="for(let n=0;n<150;n++){const match=logs.match";
if(source.split(anchor).length!==2||source.split(startup).length!==2)throw Error("Firefox driver anchor");
const contents=source.replace(startup,startup.replace(/n<\d+/,"n<450")).replace(anchor,extra+anchor);
plugin({name:"wall-depth-firefox",setup(builder){builder.onLoad({filter:/ifc-firefox-bidi-smoke[.]mjs$/u},()=>({contents,loader:"js",resolveDir:dirname(file)}));}});
process.argv.push("--wall-depth");
await import(pathToFileURL(file).href);

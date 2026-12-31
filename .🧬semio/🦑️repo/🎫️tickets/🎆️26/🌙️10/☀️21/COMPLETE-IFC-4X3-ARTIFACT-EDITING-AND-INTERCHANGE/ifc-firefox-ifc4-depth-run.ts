import {plugin} from "bun";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {pathToFileURL} from "node:url";

const file=resolve(import.meta.dirname,"ifc-firefox-bidi-smoke.mjs");
const original=readFileSync(file,"utf8");
const anchor='  await snapshot();\n  console.log(JSON.stringify({modalHistory';
const extra='  const depth=await followup("--depth",async controls=>(await import("./ifc-firefox-ifc4-depth.mjs")).checkDepth(controls));\n  console.log(JSON.stringify({depth}));\n';
if(original.split(anchor).length!==2)throw Error("Firefox driver anchor");
plugin({name:"depth-firefox",setup(builder){builder.onLoad({filter:/ifc-firefox-bidi-smoke[.]mjs$/u},()=>({contents:original.replace(anchor,extra+anchor),loader:"js",resolveDir:dirname(file)}))}});
process.argv.push("--depth");
await import(pathToFileURL(file).href);
